//! Times compress_with for each format on one folder (no other tool), and the walk + parallel read alone.
use std::time::Instant;
fn main() {
    let src = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let out = std::path::PathBuf::from(std::env::args().nth(2).unwrap());
    for (f, ext) in [(rf_archive::Format::Zip, "zip"), (rf_archive::Format::Tar, "tar"), (rf_archive::Format::TarGz, "tar.gz"), (rf_archive::Format::SevenZ, "7z")] {
        let d = out.join(format!("probe.{ext}"));
        let _ = std::fs::remove_file(&d);
        let t = Instant::now();
        let mut first = None;
        rf_archive::compress_with(std::slice::from_ref(&src), &d, f, 5, &Default::default(), &mut |p| { if first.is_none() && p.done_bytes > 0 { first = Some(t.elapsed().as_secs_f64()); } }, &|| false).unwrap();
        println!("{ext:<7} {:.2} s (first bytes after {:.2} s)", t.elapsed().as_secs_f64(), first.unwrap_or(0.0));
        let _ = std::fs::remove_file(&d);
    }
}
