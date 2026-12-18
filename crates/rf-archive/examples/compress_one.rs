//! Writes one archive with BUNKER's engine: `compress_one <source> <dest> [level]` (the format from the extension).
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dest = std::path::PathBuf::from(&a[2]);
    let name = dest.to_string_lossy().to_lowercase();
    let format = if name.ends_with(".zip") { rf_archive::Format::Zip } else if name.ends_with(".7z") { rf_archive::Format::SevenZ } else if name.ends_with(".tar.gz") { rf_archive::Format::TarGz } else if name.ends_with(".tar.zst") { rf_archive::Format::TarZst } else { rf_archive::Format::Tar };
    let level = a.get(3).and_then(|l| l.parse().ok()).unwrap_or(5);
    let st = rf_archive::compress_with(&[std::path::PathBuf::from(&a[1])], &dest, format, level, &Default::default(), &mut |_| {}, &|| false).unwrap();
    println!("{} files -> {}", st.files, st.path.display());
}
