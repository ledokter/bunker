//! Reading the files to compress ahead, on several threads.
//!
//! WHY: the tar and 7z writers read their sources one after another on the thread that compresses (or feeds the
//! compressor's threads). With thousands of small files, the opening of each (and the antivirus's look at it) is what the
//! time goes to: 20 000 files took 4.2 s to read on one thread and 0.85 s on twelve. Readers here fetch the small files in
//! the order the writer will ask for them, into memory, within a budget; the writer takes each when it gets to it.
//!
//! The budget is reserved in that order, so the file the writer waits for is always the next one fetched: no deadlock. A
//! file the writer passes over (it was not in its plan after all) is dropped when a later one is taken.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Files up to this size are fetched ahead; bigger ones are read by the writer (streaming).
pub(crate) const SMALL: u64 = 8 << 20;
/// Bytes fetched and not yet taken, at most.
const BUDGET: u64 = 256 << 20;
/// Neighbouring files one reader takes at a time.
const RUN: usize = 32;

struct State {
    /// The next file to fetch.
    next: usize,
    /// Every file before this one was taken or passed over (the one being waited for is not: it must still be fetched).
    taken_upto: usize,
    reserved: u64,
    done: BTreeMap<usize, io::Result<Vec<u8>>>,
}

struct Shared {
    plan: Vec<(PathBuf, u64)>,
    index: HashMap<PathBuf, usize>,
    state: Mutex<State>,
    room: Condvar,
    ready: Condvar,
    stop: AtomicBool,
}

/// The readers; they stop when this is dropped.
pub(crate) struct Prefetch(Arc<Shared>);

impl Prefetch {
    /// Starts fetching `files` (path, size), in that order. Sizes over [`SMALL`] are left out.
    pub(crate) fn start(files: impl IntoIterator<Item = (PathBuf, u64)>) -> Prefetch {
        let plan: Vec<(PathBuf, u64)> = files.into_iter().filter(|(_, s)| *s <= SMALL).collect();
        let index = plan.iter().enumerate().map(|(i, (p, _))| (p.clone(), i)).collect();
        let shared = Arc::new(Shared {
            plan,
            index,
            state: Mutex::new(State { next: 0, taken_upto: 0, reserved: 0, done: BTreeMap::new() }),
            room: Condvar::new(),
            ready: Condvar::new(),
            stop: AtomicBool::new(false),
        });
        if shared.plan.len() > 1 {
            let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 16);
            for _ in 0..threads {
                let s = shared.clone();
                let _ = std::thread::Builder::new().name("rf-prefetch".into()).spawn(move || s.worker());
            }
        }
        Prefetch(shared)
    }

    /// The content of `path` if it was planned (waits for it), else `None` (the caller reads it itself).
    pub(crate) fn take(&self, path: &std::path::Path, cancelled: &dyn Fn() -> bool) -> Option<io::Result<Vec<u8>>> {
        let s = &self.0;
        if s.plan.len() <= 1 {
            return None;
        }
        let &i = s.index.get(path)?;
        let mut st = s.state.lock().unwrap();
        if i < st.taken_upto {
            return None;
        }
        // whatever comes before was passed over: its memory goes back
        let skipped: Vec<usize> = st.done.range(..i).map(|(k, _)| *k).collect();
        for k in skipped {
            st.done.remove(&k);
            st.reserved = st.reserved.saturating_sub(s.plan[k].1.max(1));
        }
        st.taken_upto = i;
        s.room.notify_all();
        loop {
            if let Some(r) = st.done.remove(&i) {
                st.taken_upto = i + 1;
                st.reserved = st.reserved.saturating_sub(s.plan[i].1.max(1));
                s.room.notify_all();
                return Some(r);
            }
            if cancelled() || s.stop.load(Ordering::Relaxed) {
                return None;
            }
            st = s.ready.wait_timeout(st, Duration::from_millis(25)).unwrap().0;
        }
    }
}

impl Drop for Prefetch {
    fn drop(&mut self) {
        self.0.stop.store(true, Ordering::Relaxed);
        self.0.room.notify_all();
        self.0.ready.notify_all();
    }
}

impl Shared {
    fn worker(&self) {
        loop {
            // a run of neighbouring files (the same folder, mostly), read one after another: twelve threads opening the
            // next twelve files of one folder got in each other's way (20 000 files: 2.2 s, against 0.8 s for twelve
            // threads each in its own part of the tree)
            let (from, to) = {
                let mut st = self.state.lock().unwrap();
                loop {
                    if self.stop.load(Ordering::Relaxed) || st.next >= self.plan.len() {
                        return;
                    }
                    // (files already passed over are not fetched)
                    if st.next < st.taken_upto {
                        st.next = st.taken_upto;
                        continue;
                    }
                    let need = self.plan[st.next].1.max(1);
                    if st.reserved == 0 || st.reserved + need <= BUDGET {
                        let from = st.next;
                        let mut to = from;
                        while to < self.plan.len() && to - from < RUN && (to == from || st.reserved + self.plan[to].1.max(1) <= BUDGET) {
                            st.reserved += self.plan[to].1.max(1);
                            to += 1;
                        }
                        st.next = to;
                        break (from, to);
                    }
                    st = self.room.wait_timeout(st, Duration::from_millis(50)).unwrap().0;
                }
            };
            for i in from..to {
                if self.stop.load(Ordering::Relaxed) {
                    return;
                }
                let r = std::fs::read(&self.plan[i].0);
                let mut st = self.state.lock().unwrap();
                if i < st.taken_upto {
                    // passed over while it was read
                    st.reserved = st.reserved.saturating_sub(self.plan[i].1.max(1));
                    self.room.notify_all();
                } else {
                    st.done.insert(i, r);
                    self.ready.notify_all();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_out_every_file_in_order_and_survives_skips() {
        let d = std::env::temp_dir().join(format!("rf-prefetch-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mut files = Vec::new();
        for i in 0..200 {
            let p = d.join(format!("{i}.txt"));
            std::fs::write(&p, format!("file {i}")).unwrap();
            files.push((p, format!("file {i}").len() as u64));
        }
        // the first one asked for at once, before any reader got to it (it was passed over and waited for forever)
        for _ in 0..20 {
            let pf = Prefetch::start(files.clone());
            assert_eq!(pf.take(&files[0].0, &|| false).expect("planned").unwrap(), b"file 0");
        }
        let pf = Prefetch::start(files.clone());
        for (i, (p, _)) in files.iter().enumerate() {
            if i % 7 == 3 {
                continue; // passed over
            }
            let got = pf.take(p, &|| false).expect("planned").unwrap();
            assert_eq!(got, format!("file {i}").into_bytes());
        }
        // a file passed over is not handed out afterwards
        assert!(pf.take(&files[3].0, &|| false).is_none());
        drop(pf);
        let _ = std::fs::remove_dir_all(&d);
    }
}
