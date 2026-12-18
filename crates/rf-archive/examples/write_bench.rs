//! How fast this machine creates many small files, by strategy: what an extraction of 20 000 small members spends its time on
//! (creating, writing, setting the time, closing: the antivirus scans a file when it is closed).
//! `cargo run --release -p rf-archive --example write_bench -- <dest-dir> [files] [size]`

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};

fn paths(root: &Path, n: usize) -> Vec<PathBuf> {
    // in archive order: the files of one folder one after another (BENCH_SPREAD=1: round robin over the folders)
    if std::env::var_os("BENCH_SPREAD").is_some() {
        return (0..n).map(|i| root.join(format!("d{}", i % 40)).join(format!("s{}", (i / 40) % 25)).join(format!("f{i}.txt"))).collect();
    }
    (0..n).map(|i| root.join(format!("d{}", i / 500)).join(format!("s{}", (i / 20) % 25)).join(format!("f{i}.txt"))).collect()
}

fn dirs(list: &[PathBuf]) {
    let mut seen = std::collections::HashSet::new();
    for p in list {
        let d = p.parent().unwrap().to_path_buf();
        if seen.insert(d.clone()) {
            fs::create_dir_all(d).unwrap();
        }
    }
}

fn write_one(p: &Path, data: &[u8], mtime: bool) -> File {
    let mut f = OpenOptions::new().write(true).create_new(true).open(p).unwrap();
    f.write_all(data).unwrap();
    if mtime {
        let _ = f.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000));
    }
    f
}

fn closer_pool(n: usize) -> (std::sync::mpsc::SyncSender<File>, Vec<std::thread::JoinHandle<()>>) {
    let (tx, rx) = sync_channel::<File>(4096);
    let rx: Arc<Mutex<Receiver<File>>> = Arc::new(Mutex::new(rx));
    let hs = (0..n)
        .map(|_| {
            let rx = rx.clone();
            std::thread::spawn(move || {
                loop {
                    let f = rx.lock().unwrap().recv();
                    match f {
                        Ok(f) => drop(f),
                        Err(_) => return,
                    }
                }
            })
        })
        .collect();
    (tx, hs)
}

fn run(name: &str, root: &Path, n: usize, _data: &[u8], f: impl FnOnce(&[PathBuf])) {
    let _ = fs::remove_dir_all(root);
    let list = paths(root, n);
    if std::env::var_os("BENCH_NODIRS").is_none() {
        dirs(&list);
    } else {
        fs::create_dir_all(root).unwrap();
    }
    let t = Instant::now();
    f(&list);
    println!("{name:<44} {:>6.2} s", t.elapsed().as_secs_f64());
    let _ = fs::remove_dir_all(root);
}

fn main() {
    let mut a = std::env::args().skip(1);
    let dest = PathBuf::from(a.next().expect("dest dir"));
    let n: usize = a.next().map_or(20_000, |s| s.parse().unwrap());
    let size: usize = a.next().map_or(4_000, |s| s.parse().unwrap());
    // realistic text (what an antivirus reads through), not one repeated byte
    let mut data = Vec::with_capacity(size);
    let mut k: u64 = 12345;
    while data.len() < size {
        k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.extend_from_slice(format!("ligne {} du fichier {} valeur {}\n", k % 1000, k >> 40, k % 77777).as_bytes());
    }
    data.truncate(size);
    let cpus = std::thread::available_parallelism().map_or(4, |n| n.get());
    println!("{n} files of {size} bytes, {cpus} hardware threads");
    let root = dest.join("wb");
    if let Some(src) = std::env::var_os("BENCH_SRC") {
        // the real files of a folder, read first, then written by this (unsigned) program in archive order
        fn walk(d: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>, base: &Path) {
            let mut v: Vec<_> = fs::read_dir(d).unwrap().flatten().collect();
            v.sort_by_key(|e| e.file_name());
            for e in v {
                if e.file_type().unwrap().is_dir() {
                    walk(&e.path(), out, base);
                } else {
                    out.push((e.path().strip_prefix(base).unwrap().to_path_buf(), fs::read(e.path()).unwrap()));
                }
            }
        }
        let src = PathBuf::from(src);
        let mut files = Vec::new();
        walk(&src, &mut files, &src);
        // BENCH_PART=k/n: only every n-th file from k, into a folder of its own (several processes at once)
        let (part, parts) = std::env::var("BENCH_PART").ok().and_then(|p| p.split_once('/').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()))).unwrap_or((0, 1));
        let files: Vec<_> = files.into_iter().enumerate().filter(|(i, _)| i % parts == part).map(|(_, f)| f).collect();
        let root = dest.join(format!("wb{part}"));
        if std::env::var_os("BENCH_VARIANTS").is_some() {
            use std::os::windows::fs::OpenOptionsExt;
            let files: Vec<_> = files.iter().take(5000).collect();
            let variants: Vec<(&str, Box<dyn Fn(&Path, &[u8])>)> = vec![
                ("create_new write", Box::new(|p, d| { let mut f = OpenOptions::new().write(true).create_new(true).open(p).unwrap(); f.write_all(d).unwrap(); })),
                ("create_new read+write", Box::new(|p, d| { let mut f = OpenOptions::new().read(true).write(true).create_new(true).open(p).unwrap(); f.write_all(d).unwrap(); })),
                ("create_new write, share 0", Box::new(|p, d| { let mut f = OpenOptions::new().write(true).create_new(true).share_mode(0).open(p).unwrap(); f.write_all(d).unwrap(); })),
                ("fs::write (create always)", Box::new(|p, d| fs::write(p, d).unwrap())),
                ("create_new, set_len first", Box::new(|p, d| { let mut f = OpenOptions::new().write(true).create_new(true).open(p).unwrap(); f.set_len(d.len() as u64).unwrap(); f.write_all(d).unwrap(); })),
                ("create_new, sequential flag", Box::new(|p, d| { let mut f = OpenOptions::new().write(true).create_new(true).custom_flags(0x0800_0000).open(p).unwrap(); f.write_all(d).unwrap(); })),
                ("create_new, write-through", Box::new(|p, d| { let mut f = OpenOptions::new().write(true).create_new(true).custom_flags(0x8000_0000).open(p).unwrap(); f.write_all(d).unwrap(); })),
                ("create_new, temporary attribute", Box::new(|p, d| { let mut f = OpenOptions::new().write(true).create_new(true).attributes(0x100).open(p).unwrap(); f.write_all(d).unwrap(); })),
                ("create_new, mtime", Box::new(|p, d| { let mut f = OpenOptions::new().write(true).create_new(true).open(p).unwrap(); f.write_all(d).unwrap(); let _ = f.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000)); })),
            ];
            for (k, (name, w)) in variants.iter().enumerate() {
                let r = dest.join(format!("var{k}"));
                let _ = fs::remove_dir_all(&r);
                let t = Instant::now();
                for (rel, data) in &files {
                    let p = r.join(rel);
                    fs::create_dir_all(p.parent().unwrap()).unwrap();
                    w(&p, data);
                }
                println!("{name:<36} {:>6.2} s", t.elapsed().as_secs_f64());
                let _ = fs::remove_dir_all(&r);
            }
            return;
        }
        let list = if parts > 1 { vec![4usize] } else { vec![1usize, 4, 12] };
        for threads in list {
            let _ = fs::remove_dir_all(&root);
            let t = Instant::now();
            let next = std::sync::atomic::AtomicUsize::new(0);
            std::thread::scope(|s| {
                for _ in 0..threads {
                    s.spawn(|| loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((rel, data)) = files.get(i) else { return };
                        let p = root.join(rel);
                        fs::create_dir_all(p.parent().unwrap()).unwrap();
                        drop(write_one(&p, data, true));
                    });
                }
            });
            println!("real files ({}), {threads} threads          {:>6.2} s", files.len(), t.elapsed().as_secs_f64());
        }
        let _ = fs::remove_dir_all(&root);
        return;
    }
    if std::env::var_os("BENCH_DIRS").is_some() {
        run("1 thread, create_dir_all per file", &root, n, &data, |l| {
            for p in l {
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                drop(write_one(p, &data, true));
            }
        });
        run("1 thread, read from a zip being read too", &root, n, &data, |l| {
            for p in l {
                drop(write_one(p, &data, true));
            }
        });
        return;
    }
    run("1 thread, close inline", &root, n, &data, |l| {
        for p in l {
            drop(write_one(p, &data, true));
        }
    });
    run("1 thread, close inline, no mtime", &root, n, &data, |l| {
        for p in l {
            drop(write_one(p, &data, false));
        }
    });
    for closers in [4, 8, 16, 32] {
        run(&format!("1 thread writes, {closers} closer threads"), &root, n, &data, |l| {
            let (tx, hs) = closer_pool(closers);
            for p in l {
                tx.send(write_one(p, &data, true)).unwrap();
            }
            drop(tx);
            hs.into_iter().for_each(|h| h.join().unwrap());
        });
    }
    for threads in [2, 4, cpus.saturating_sub(1).max(2), cpus * 2] {
        run(&format!("{threads} threads, close inline"), &root, n, &data, |l| {
            let next = std::sync::atomic::AtomicUsize::new(0);
            std::thread::scope(|s| {
                for _ in 0..threads {
                    s.spawn(|| {
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(p) = l.get(i) else { return };
                            drop(write_one(p, &data, true));
                        }
                    });
                }
            });
        });
    }
    for (threads, closers) in [(4, 16), (cpus.saturating_sub(1).max(2), 16), (4, 32)] {
        run(&format!("{threads} threads write, {closers} closer threads"), &root, n, &data, |l| {
            let (tx, hs) = closer_pool(closers);
            let next = std::sync::atomic::AtomicUsize::new(0);
            std::thread::scope(|s| {
                for _ in 0..threads {
                    let tx = tx.clone();
                    let next = &next;
                    let data = &data;
                    s.spawn(move || {
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(p) = l.get(i) else { return };
                            tx.send(write_one(p, data, true)).unwrap();
                        }
                    });
                }
            });
            drop(tx);
            hs.into_iter().for_each(|h| h.join().unwrap());
        });
    }
}
