//! Where an extraction through rarchive spends its time: decoding only (no file written), decoding into plain files, and
//! BUNKER's whole extraction (`rf_archive::extract`).
//! `cargo run --release -p rf-archive --example own_probe -- <dest-dir> <archive>`

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

struct Null;
impl rarchive::Sink for Null {
    fn begin(&mut self, _: &rarchive::Entry) -> std::io::Result<bool> {
        Ok(true)
    }
    fn data(&mut self, _: &[u8]) -> std::io::Result<()> {
        Ok(())
    }
    fn end(&mut self, _: &rarchive::Entry) -> std::io::Result<()> {
        Ok(())
    }
}

struct Plain {
    dest: PathBuf,
    f: Option<File>,
}

static T_BEGIN: AtomicU64 = AtomicU64::new(0);
static T_DATA: AtomicU64 = AtomicU64::new(0);
static T_END: AtomicU64 = AtomicU64::new(0);
static N_DATA: AtomicU64 = AtomicU64::new(0);
fn add(t: &AtomicU64, from: Instant) {
    t.fetch_add(from.elapsed().as_micros() as u64, Ordering::Relaxed);
}
impl rarchive::Sink for Plain {
    fn begin(&mut self, e: &rarchive::Entry) -> std::io::Result<bool> {
        let t = Instant::now();
        let r = self.begin2(e);
        add(&T_BEGIN, t);
        r
    }
    fn data(&mut self, b: &[u8]) -> std::io::Result<()> {
        let t = Instant::now();
        N_DATA.fetch_add(1, Ordering::Relaxed);
        let r = if std::env::var_os("PROBE_FAKE").is_some() { self.f.as_mut().unwrap().write_all(&vec![b'x'; b.len()]) } else { self.f.as_mut().unwrap().write_all(b) };
        add(&T_DATA, t);
        r
    }
    fn end(&mut self, _: &rarchive::Entry) -> std::io::Result<()> {
        let t = Instant::now();
        self.f = None;
        add(&T_END, t);
        Ok(())
    }
}

impl Plain {
    fn begin2(&mut self, e: &rarchive::Entry) -> std::io::Result<bool> {
        let p = self.dest.join(&e.name);
        if e.is_dir {
            fs::create_dir_all(&p)?;
            return Ok(false);
        }
        fs::create_dir_all(p.parent().unwrap())?;
        self.f = Some(OpenOptions::new().write(true).create_new(true).open(p)?);
        Ok(true)
    }
}

fn main() {
    let mut a = std::env::args().skip(1);
    let dest = PathBuf::from(a.next().unwrap());
    let arc = PathBuf::from(a.next().unwrap());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let ar = rarchive::Archive::open(&arc).unwrap();
    let t = Instant::now();
    ar.extract_parallel(threads, || Null).unwrap();
    println!("decode only, {threads} threads        {:>6.2} s", t.elapsed().as_secs_f64());
    for n in [1] {
        let d = dest.join("plain");
        let _ = fs::remove_dir_all(&d);
        let t = Instant::now();
        ar.extract_parallel(n, || Plain { dest: d.clone(), f: None }).unwrap();
        println!("plain files, {n:>2} threads          {:>6.2} s", t.elapsed().as_secs_f64());
        let s = |a: &AtomicU64| a.load(Ordering::Relaxed) as f64 / 1e6;
        println!("  begin (folder + create) {:.2} s, data {:.2} s in {} writes, end (close) {:.2} s", s(&T_BEGIN), s(&T_DATA), N_DATA.load(Ordering::Relaxed), s(&T_END));
        let _ = fs::remove_dir_all(&d);
    }
    if std::env::var_os("PROBE_SKIP_BUNKER").is_some() {
        return;
    }
    let d = dest.join("bunker");
    let _ = fs::remove_dir_all(&d);
    let t = Instant::now();
    rf_archive::extract(&arc, &d, &mut |_| {}, &|| false).unwrap();
    println!("rf_archive::extract                 {:>6.2} s", t.elapsed().as_secs_f64());
    let _ = fs::remove_dir_all(&d);
}
