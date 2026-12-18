//! Mounting disk images as drives, whatever their kind.
//!
//! * `.iso`, `.vhd`, `.vhdx`: attached by Windows' virtual disk service (`AttachVirtualDisk`, what Explorer's Mount uses), not
//!   through the shell's "mount" verb: that verb disappears when another program takes the `.iso` type over (issue 310's menu
//!   item then vanished). A VHD that needs rights the user does not have is handed to the shell's verb (it asks for them).
//! * CD / DVD images Windows cannot mount (`.bin` / `.cue`, `.img`, `.mdf` / `.mds`, `.nrg`, `.cdi`, `.ccd`): their data track
//!   is found (2048-, 2352- or 2336-byte sectors, Nero's offset) and copied once as a plain ISO into BUNKER's folder, which is
//!   mounted. An `.img` that is already a plain ISO is mounted as one.
//!
//! The drive letters the image got are found by comparing the drives before and after.

use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Extensions [`mount`] takes.
pub const EXTENSIONS: &[&str] = &["iso", "img", "vhd", "vhdx", "bin", "cue", "mdf", "mds", "nrg", "cdi", "ccd", "udf"];

/// Whether `p` is an image [`mount`] can try.
pub fn is_mountable(p: &Path) -> bool {
    let e = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    EXTENSIONS.contains(&e.as_str())
}

/// Where the data track of a CD / DVD image is, in its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Where the track's first sector starts.
    pub base: u64,
    /// Bytes per sector in the file (2048, 2352, 2336).
    pub sector: u64,
    /// Bytes before the 2048 bytes of data in each sector (0, 16 for Mode 1, 24 for Mode 2 Form 1, 8 for 2336).
    pub header: u64,
}

impl Layout {
    /// A plain ISO: nothing to convert.
    pub fn is_plain(&self) -> bool {
        self.base == 0 && self.sector == 2048
    }
}

/// Finds the data track: the ISO 9660 (`CD001`) or UDF (`BEA01`) volume descriptor at sector 16, for each sector layout and
/// start the image formats use (0; Nero's old 300 KB offset; a CloneCD / Alcohol pregap of 150 sectors).
pub fn find_layout(f: &mut (impl Read + Seek)) -> Option<Layout> {
    const LAYOUTS: [(u64, u64); 5] = [(2048, 0), (2352, 16), (2352, 24), (2336, 8), (2448, 16)];
    for base in [0u64, 307_200, 150 * 2352] {
        for (sector, header) in LAYOUTS {
            let at = base + 16 * sector + header;
            let mut id = [0u8; 6];
            if f.seek(SeekFrom::Start(at)).is_err() || f.read_exact(&mut id).is_err() {
                continue;
            }
            if &id[1..6] == b"CD001" || &id[1..6] == b"BEA01" {
                return Some(Layout { base, sector, header });
            }
        }
    }
    None
}

/// Copies the data track of `from` into a plain ISO at `to` (2048 bytes of each sector). `progress(done, total)`.
pub fn to_iso(from: &Path, layout: Layout, to: &Path, progress: &mut dyn FnMut(u64, u64), cancelled: &dyn Fn() -> bool) -> Result<()> {
    let mut f = File::open(from).with_context(|| from.display().to_string())?;
    let len = f.metadata()?.len();
    let sectors = len.saturating_sub(layout.base) / layout.sector;
    f.seek(SeekFrom::Start(layout.base))?;
    let mut r = std::io::BufReader::with_capacity(4 << 20, f);
    let tmp = to.with_extension("iso.part");
    let mut w = BufWriter::with_capacity(4 << 20, File::create(&tmp).with_context(|| tmp.display().to_string())?);
    let mut buf = vec![0u8; layout.sector as usize];
    let res = (|| -> Result<()> {
        for i in 0..sectors {
            if i % 4096 == 0 {
                if cancelled() {
                    bail!("cancelled");
                }
                progress(i, sectors);
            }
            r.read_exact(&mut buf)?;
            let h = layout.header as usize;
            w.write_all(&buf[h..h + 2048])?;
        }
        w.flush()?;
        Ok(())
    })();
    drop(w);
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, to)?;
    progress(sectors, sectors);
    Ok(())
}

/// The file that holds the data of a cue / mds / ccd sheet (the `.bin`, `.mdf`, `.img` beside it).
pub fn data_file(p: &Path) -> PathBuf {
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "cue" => {
            // FILE "name.bin" BINARY
            let text = std::fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            for line in text.lines() {
                let l = line.trim();
                if l.len() > 5 && l[..5].eq_ignore_ascii_case("FILE ") {
                    let rest = &l[5..];
                    let name = if let Some(r) = rest.strip_prefix('"') { r.split('"').next().unwrap_or("") } else { rest.split_whitespace().next().unwrap_or("") };
                    let cand = p.with_file_name(name);
                    if cand.is_file() {
                        return cand;
                    }
                }
            }
            p.with_extension("bin")
        }
        "mds" => p.with_extension("mdf"),
        "ccd" => p.with_extension("img"),
        _ => p.to_path_buf(),
    }
}

/// A mounted image: the drive letters it got, and the file that was attached (the image itself, or the ISO made from it).
#[derive(Debug, Clone)]
pub struct Mounted {
    pub letters: Vec<char>,
    pub attached: PathBuf,
}

/// The image needs rights the user does not have here: the caller hands it to the shell's own Mount, which asks for them.
#[derive(Debug, Clone, Copy)]
pub struct NeedsShell;
impl std::fmt::Display for NeedsShell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the image needs the shell's Mount")
    }
}
impl std::error::Error for NeedsShell {}

/// Where the ISOs made from other images are kept.
pub fn converted_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("bunker").join("mounted")
}

/// Mounts `image` (see the module docs). Blocking: call off the interface thread. `progress(done, total)` while an image is
/// converted.
#[cfg(windows)]
pub fn mount(image: &Path, progress: &mut dyn FnMut(u64, u64), cancelled: &dyn Fn() -> bool) -> Result<Mounted> {
    let ext = image.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "vhd" | "vhdx" => return attach(image, ext == "vhdx", false),
        "iso" | "udf" => return attach(image, false, true),
        _ => {}
    }
    let data = data_file(image);
    let mut f = File::open(&data).with_context(|| data.display().to_string())?;
    let Some(layout) = find_layout(&mut f) else {
        bail!("{}", crate::tr::tr("This image holds no data track BUNKER can mount (an audio CD, or a format it does not know)."));
    };
    drop(f);
    if layout.is_plain() {
        // a plain ISO under another name: attached as one
        if let Ok(m) = attach(&data, false, true) {
            return Ok(m);
        }
    }
    let dir = converted_dir();
    std::fs::create_dir_all(&dir)?;
    let stem = data.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    let modified = std::fs::metadata(&data).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let iso = dir.join(format!("{stem}-{modified:x}.iso"));
    if !iso.is_file() {
        to_iso(&data, layout, &iso, progress, cancelled)?;
    }
    attach(&iso, false, true)
}

#[cfg(windows)]
fn drives() -> u32 {
    // SAFETY: no arguments
    unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() }
}

#[cfg(windows)]
fn attach(path: &Path, vhdx: bool, iso: bool) -> Result<Mounted> {
    use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, ERROR_PRIVILEGE_NOT_HELD, HANDLE};
    use windows::Win32::Storage::Vhd::*;
    use windows::core::{GUID, HSTRING};
    const VENDOR_MICROSOFT: GUID = GUID::from_u128(0xec984aec_a0f9_47e9_901f_71415a66345b);
    let device = if iso { VIRTUAL_STORAGE_TYPE_DEVICE_ISO } else if vhdx { VIRTUAL_STORAGE_TYPE_DEVICE_VHDX } else { VIRTUAL_STORAGE_TYPE_DEVICE_VHD };
    let st = VIRTUAL_STORAGE_TYPE { DeviceId: device, VendorId: VENDOR_MICROSOFT };
    let before = drives();
    let mut h = HANDLE::default();
    let access = if iso { VIRTUAL_DISK_ACCESS_READ } else { VIRTUAL_DISK_ACCESS_ATTACH_RW | VIRTUAL_DISK_ACCESS_GET_INFO };
    // SAFETY: valid storage type, path and out handle
    let e = unsafe { OpenVirtualDisk(&st, &HSTRING::from(path.as_os_str()), access, OPEN_VIRTUAL_DISK_FLAG_NONE, None, &mut h) };
    if e.is_err() {
        if e == ERROR_ACCESS_DENIED || e == ERROR_PRIVILEGE_NOT_HELD {
            return Err(NeedsShell.into());
        }
        return Err(anyhow::Error::new(windows::core::Error::from(e.to_hresult())).context(path.display().to_string()));
    }
    let flags = if iso { ATTACH_VIRTUAL_DISK_FLAG_READ_ONLY | ATTACH_VIRTUAL_DISK_FLAG_PERMANENT_LIFETIME } else { ATTACH_VIRTUAL_DISK_FLAG_PERMANENT_LIFETIME };
    // SAFETY: an open virtual disk handle
    let mut e = unsafe { AttachVirtualDisk(h, None, flags, 0, None, None) };
    if e == windows::Win32::Foundation::ERROR_OPERATION_ABORTED {
        // the first attach after the virtual disk service starts can be aborted (seen: 0x800703E3, then fine at once)
        std::thread::sleep(std::time::Duration::from_millis(400));
        // SAFETY: as above
        e = unsafe { AttachVirtualDisk(h, None, flags, 0, None, None) };
    }
    // SAFETY: our handle (with PERMANENT_LIFETIME the disk stays attached when it closes)
    unsafe {
        let _ = CloseHandle(h);
    }
    if e.is_err() {
        if e == ERROR_ACCESS_DENIED || e == ERROR_PRIVILEGE_NOT_HELD {
            return Err(NeedsShell.into());
        }
        return Err(anyhow::Error::new(windows::core::Error::from(e.to_hresult())).context(path.display().to_string()));
    }
    // the new letters (the mount manager gives them a moment after)
    let mut letters = Vec::new();
    for _ in 0..50 {
        let new = drives() & !before;
        if new != 0 {
            letters = (0..26).filter(|i| new & (1 << i) != 0).map(|i| (b'A' + i as u8) as char).collect();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(Mounted { letters, attached: path.to_path_buf() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// A tiny image: `sectors` sectors of `size` bytes, the 2048 data bytes at `header`, sector 16 holding a volume descriptor.
    fn image(base: usize, size: usize, header: usize, sectors: usize) -> Vec<u8> {
        let mut v = vec![0xAAu8; base];
        for i in 0..sectors {
            let mut s = vec![0x11u8; size];
            for b in &mut s[header..header + 2048] {
                *b = (i % 251) as u8;
            }
            if i == 16 {
                s[header] = 1;
                s[header + 1..header + 6].copy_from_slice(b"CD001");
            }
            v.extend_from_slice(&s);
        }
        v
    }

    #[test]
    fn finds_the_data_track_of_each_layout() {
        for (base, size, header) in [(0, 2048, 0), (0, 2352, 16), (0, 2352, 24), (307_200, 2048, 0), (0, 2336, 8)] {
            let img = image(base, size, header, 20);
            let l = find_layout(&mut Cursor::new(&img)).expect("found");
            assert_eq!((l.base, l.sector, l.header), (base as u64, size as u64, header as u64));
        }
        assert!(find_layout(&mut Cursor::new(vec![0u8; 100_000])).is_none(), "an audio CD / random data: none");
    }

    #[test]
    fn converts_raw_sectors_to_a_plain_iso() {
        let d = std::env::temp_dir().join(format!("rf-diskimage-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        let bin = d.join("x.bin");
        std::fs::write(&bin, image(0, 2352, 16, 20)).unwrap();
        let layout = find_layout(&mut File::open(&bin).unwrap()).unwrap();
        let iso = d.join("x.iso");
        to_iso(&bin, layout, &iso, &mut |_, _| {}, &|| false).unwrap();
        let out = std::fs::read(&iso).unwrap();
        assert_eq!(out.len(), 20 * 2048);
        assert_eq!(&out[16 * 2048 + 1..16 * 2048 + 6], b"CD001");
        assert!(out[5 * 2048..6 * 2048].iter().all(|&b| b == 5));
        let cue = d.join("x.cue");
        std::fs::write(&cue, "FILE \"x.bin\" BINARY\n  TRACK 01 MODE1/2352\n").unwrap();
        assert_eq!(data_file(&cue), bin);
        let _ = std::fs::remove_dir_all(&d);
    }
}
