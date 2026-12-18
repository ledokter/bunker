//! Lists and extracts every archive of a folder with BUNKER's engine and compares what comes out with the reference files of the
//! same name (`<dir>/ref`). Also writes `nombres.txt.lz` and `t.tar.lz` with lzma-rust2's lzip writer first (no lzip tool needed).
//! `cargo run --release -p rf-archive --example formats_check -- <dir> <out-dir>`

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn files(d: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(d).unwrap().flatten() {
        if e.file_type().unwrap().is_dir() {
            files(&e.path(), out);
        } else {
            out.push(e.path());
        }
    }
}

fn main() {
    let mut a = std::env::args().skip(1);
    let dir = PathBuf::from(a.next().unwrap());
    let out = PathBuf::from(a.next().unwrap());
    let reference = dir.join("ref");
    let mut refs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut all = Vec::new();
    files(&reference, &mut all);
    for p in &all {
        refs.insert(p.file_name().unwrap().to_string_lossy().into_owned(), fs::read(p).unwrap());
    }
    // lzip samples
    let lz = |data: &[u8], to: &Path| {
        let mut w = lzma_rust2::LzipWriter::new(fs::File::create(to).unwrap(), lzma_rust2::LzipOptions::default());
        w.write_all(data).unwrap();
        w.finish().unwrap();
    };
    lz(&refs["nombres.txt"], &dir.join("nombres.txt.lz"));
    let mut tar = tar::Builder::new(Vec::new());
    tar.append_dir_all(".", &reference).unwrap();
    lz(&tar.into_inner().unwrap(), &dir.join("t.tar.lz"));

    let mut names: Vec<PathBuf> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    names.sort();
    let mut failed = 0;
    for arc in names {
        let name = arc.file_name().unwrap().to_string_lossy().into_owned();
        let listed = match rf_archive::list(&arc) {
            Ok(l) => l,
            Err(e) => {
                println!("{name:<22} LIST FAILED: {e:#}");
                failed += 1;
                continue;
            }
        };
        let d = out.join(&name);
        let _ = fs::remove_dir_all(&d);
        match rf_archive::extract(&arc, &d, &mut |_| {}, &|| false) {
            Ok(st) => {
                let mut got = Vec::new();
                files(&d, &mut got);
                let (mut same, mut differ) = (0, 0);
                for p in &got {
                    if let Some(want) = refs.get(&p.file_name().unwrap().to_string_lossy().into_owned()) {
                        if &fs::read(p).unwrap() == want { same += 1 } else { differ += 1 }
                    }
                }
                if differ > 0 {
                    failed += 1;
                }
                println!(
                    "{name:<22} listed {:>3}, extracted {:>3} files ({} bytes), {same} identical to the reference, {differ} DIFFERENT",
                    listed.len(),
                    st.files,
                    st.bytes
                );
            }
            Err(e) => {
                println!("{name:<22} EXTRACT FAILED: {e:#}");
                failed += 1;
            }
        }
        let _ = fs::remove_dir_all(&d);
    }
    println!("{failed} failure(s)");
}
