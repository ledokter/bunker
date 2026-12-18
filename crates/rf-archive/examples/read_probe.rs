//! How long reading every file of a folder takes in this process: walking, then reading on 1 and on N threads.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Instant;
fn walk(d: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).unwrap().flatten() {
        if e.file_type().unwrap().is_dir() { walk(&e.path(), out) } else { out.push(e.path()) }
    }
}
fn main() {
    let src = PathBuf::from(std::env::args().nth(1).unwrap());
    let t = Instant::now();
    let mut files = Vec::new();
    walk(&src, &mut files);
    println!("walk: {} files {:.2} s", files.len(), t.elapsed().as_secs_f64());
    for threads in [1usize, 4, 12] {
        let t = Instant::now();
        let chunk = files.len().div_ceil(threads);
        std::thread::scope(|s| {
            for part in files.chunks(chunk) {
                s.spawn(move || {
                    let mut buf = Vec::new();
                    for p in part {
                        buf.clear();
                        std::fs::File::open(p).unwrap().read_to_end(&mut buf).unwrap();
                    }
                });
            }
        });
        println!("read on {threads:>2} threads: {:.2} s", t.elapsed().as_secs_f64());
    }
}
