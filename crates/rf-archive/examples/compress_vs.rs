//! Compressing a folder: BUNKER's engine against 7-Zip (`7z a`) and Windows' `tar.exe`, taking turns, best of `rounds`.
//! `cargo run --release -p rf-archive --example compress_vs -- <out-dir> <rounds> <format: zip|7z|tgz|tzst> <source-dir>...`
//! (SEVENZIP: the 7z.exe to use; level 5, each tool's default.)

use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

fn main() {
    let mut a = std::env::args().skip(1);
    let out = PathBuf::from(a.next().unwrap());
    let rounds: usize = a.next().unwrap().parse().unwrap();
    let fmt = a.next().unwrap();
    let sources: Vec<PathBuf> = a.map(PathBuf::from).collect();
    let seven = std::env::var("SEVENZIP").unwrap_or_else(|_| "7z".into());
    std::fs::create_dir_all(&out).unwrap();
    for src in &sources {
        let name = src.file_name().unwrap().to_string_lossy().into_owned();
        let (format, ext, sevent, tarflag) = match fmt.as_str() {
            "zip" => (rf_archive::Format::Zip, "zip", Some("-tzip"), Some("--format=zip")),
            "7z" => (rf_archive::Format::SevenZ, "7z", Some("-t7z"), None),
            "tgz" => (rf_archive::Format::TarGz, "tar.gz", None, Some("-z")),
            "tzst" => (rf_archive::Format::TarZst, "tar.zst", None, Some("--zstd")),
            _ => panic!("format"),
        };
        let mut best = [f64::MAX; 3];
        let mut size = [0u64; 3];
        for r in 0..rounds {
            for k in 0..3 {
                let which = (k + r) % 3;
                let dest = out.join(format!("{name}-{which}.{ext}"));
                let _ = std::fs::remove_file(&dest);
                let t = Instant::now();
                let ok = match which {
                    0 => rf_archive::compress_with(std::slice::from_ref(src), &dest, format, 5, &Default::default(), &mut |_| {}, &|| false).is_ok(),
                    1 => sevent.is_some_and(|tf| {
                        Command::new(&seven).args(["a", tf, "-mx5", "-bso0", "-bsp0"]).arg(&dest).arg(src).status().is_ok_and(|s| s.success())
                    }),
                    _ => tarflag.is_some_and(|f| {
                        Command::new(r"C:\Windows\System32\tar.exe").arg("-c").arg(f).arg("-f").arg(&dest).arg("-C").arg(src.parent().unwrap()).arg(&name).status().is_ok_and(|s| s.success())
                    }),
                };
                if ok {
                    best[which] = best[which].min(t.elapsed().as_secs_f64());
                    size[which] = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
                }
                let _ = std::fs::remove_file(&dest);
            }
        }
        let show = |i: usize| if best[i] == f64::MAX { "        —".to_string() } else { format!("{:7.2} s {:>6} MB", best[i], size[i] >> 20) };
        println!("{name:<10} {fmt:<5} BUNKER {}   7-Zip {}   tar {}", show(0), show(1), show(2));
    }
}
