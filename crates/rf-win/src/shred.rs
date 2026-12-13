//! Secure deletion: a file's bytes are overwritten with random data and its name erased before it is removed (the context menu's
//! "Kalıcı olarak yok et…"), and the free space of a spinning disk can be wiped the same way (`cipher /w`'s method), so that what
//! was deleted before does not come back.
//!
//! One pass of random bytes, written over the whole file, as NIST SP 800-88 Rev. 1's "Clear" prescribes. That is certain only on a
//! disk with plates: an SSD's controller writes new data wherever it likes, so overwriting a file's address says nothing about the
//! cells its old bytes sit in. On an SSD the erasure is left to what the system and the disk already do — the TRIM that NTFS sends
//! when a file is deleted, and `defrag /L` (see [`retrim`]) for the space freed before that.
//!
//! Everything here blocks (it writes a disk): call it from a worker thread, never from the interface's.

use std::io::Write;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{CloseHandle, FILETIME, GENERIC_WRITE};
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_COMPRESSED, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_BEGIN,
    DELETE, FILE_FLAGS_AND_ATTRIBUTES, FILE_FLAG_DELETE_ON_CLOSE, FILE_FLAG_WRITE_THROUGH, FILE_SHARE_NONE, CreateFileW, FlushFileBuffers, GetDiskFreeSpaceExW, GetVolumePathNameW,
    OPEN_EXISTING, SetEndOfFile, SetFileAttributesW, SetFilePointerEx, SetFileTime, WriteFile,
};
use windows::core::PCWSTR;

use crate::wide::{from_wide, wide};

/// The block the passes write in: big enough that the per-write cost stays small, small enough that progress and a cancel are
/// answered between blocks.
const BLOCK: usize = 1024 * 1024;
/// The files the free-space wipe fills the disk with. Several files of this size, not one huge one: a run that is killed leaves
/// less behind, and the next pass cleans it before it starts.
const FILL_FILE: u64 = 1024 * 1024 * 1024;
/// 1980-01-01 00:00:00 UTC as a Windows file time: the DOS epoch, the oldest date anything shows — after erasure a file's times
/// say nothing about when it was made or used.
const T_1980: FILETIME = FILETIME { dwLowDateTime: 0xE1D5_8000, dwHighDateTime: 0x01A8_E79F };

/// Whether the disk that holds `path` is an SSD: `None` when it cannot be told (a network share, a device that does not say).
/// Asks the volume's device whether writing costs a seek, as Windows' own disk kinds do: a disk whose head does not move has no
/// plates to leave old bytes on.
pub fn is_ssd(path: &Path) -> Option<bool> {
    // the volume root of any path on it (the device is opened by its letter)
    let mut root = [0u16; 261];
    let w = wide(path);
    if unsafe { GetVolumePathNameW(PCWSTR(w.as_ptr()), &mut root) }.is_err() {
        return None;
    }
    let root = from_wide(&root);
    crate::drives::seek_penalty(Path::new(&root)).map(|seeks| !seeks)
}

/// `buf` filled with the system's own random generator (`BCryptGenRandom` with the system-preferred RNG): unpredictable bytes,
/// no pattern a flash controller could compress away.
fn random_fill(buf: &mut [u8]) -> anyhow::Result<()> {
    let st = unsafe { BCryptGenRandom(None, buf, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    anyhow::ensure!(st.0 >= 0, "BCryptGenRandom: {st:?}");
    Ok(())
}

/// A 12-character name of [a-z0-9]: nothing to learn from it about the file it hides.
fn random_name() -> String {
    const CHARS: &[u8; 36] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut raw = [0u8; 12];
    // (a failure leaves the file its old name: better that than a panic while destroying it)
    let _ = random_fill(&mut raw);
    raw.iter().map(|b| CHARS[*b as usize % CHARS.len()] as char).collect()
}

/// A write handle on `path`. Shared with no one: what is being destroyed must not change under the pass.
fn open_write(path: &Path, flags: u32) -> anyhow::Result<windows::Win32::Foundation::HANDLE> {
    let w = wide(path);
    let h = unsafe {
        CreateFileW(
            PCWSTR(w.as_ptr()),
            GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(flags),
            None,
        )
    };
    h.map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))
}

/// Overwrites `path`'s bytes from end to end with random data — the file's own stream first, then every named one — and reports
/// how many bytes are written after each block. `cancel` is polled between blocks: a set flag ends with an error. The size stays
/// what it was: the last block is cut to the file's end, so nothing of the old length remains and no byte is added.
pub fn overwrite_file(path: &Path, cancel: &AtomicBool, progress: &dyn Fn(u64)) -> anyhow::Result<()> {
    let m = std::fs::symlink_metadata(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    let attrs = m.file_attributes();
    // a link holds none of the data, and a handle on it for writing reaches its target: only the link's own name is erased, by
    // erase_name_and_delete right after this
    if attrs & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        return Ok(());
    }
    // NTFS-compressed: a write lands in freshly allocated clusters, not the ones the old bytes sit in, so the pass would cover
    // nothing. The file is decompressed first (fileinfo's FSCTL_SET_COMPRESSION); the pass then writes into the very clusters
    // it occupied.
    if attrs & FILE_ATTRIBUTE_COMPRESSED.0 != 0 {
        crate::fileinfo::set_compressed(path, false).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    }
    // read-only would refuse the open; the other attribute bits stay as they are
    if attrs & FILE_ATTRIBUTE_READONLY.0 != 0 {
        crate::fileinfo::set_flags(path, Some(false), None).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    }
    let mut written = 0u64;
    let mut put = |open: &std::ffi::OsStr, size: u64| -> anyhow::Result<()> {
        let h = open_write(Path::new(open), FILE_FLAG_WRITE_THROUGH.0)?;
        let r = (|| -> anyhow::Result<()> {
            // through the cache is not enough for a pass whose point is the disk itself: every block reaches the plate before
            // the next one is made
            unsafe { SetFilePointerEx(h, 0, None, FILE_BEGIN)? };
            let mut buf = vec![0u8; BLOCK];
            let mut done = 0u64;
            while done < size {
                if cancel.load(Ordering::Relaxed) {
                    anyhow::bail!("{}", crate::tr::tr("İptal edildi"));
                }
                let n = BLOCK.min((size - done) as usize);
                random_fill(&mut buf[..n])?;
                unsafe { WriteFile(h, Some(&buf[..n]), None, None)? };
                done += n as u64;
                written += n as u64;
                progress(written);
            }
            unsafe { FlushFileBuffers(h)? };
            Ok(())
        })();
        let _ = unsafe { CloseHandle(h) };
        r
    };
    put(path.as_os_str(), m.len())?;
    // the named streams hold data of their own (the download mark, thumbnails of old formats): they are overwritten too
    for (name, size) in crate::fileinfo::streams(path) {
        let mut stream = path.as_os_str().to_owned();
        stream.push(":");
        stream.push(&name);
        put(&stream, size)?;
    }
    Ok(())
}

/// Erases what a file's directory entry says about it — its size, its dates, its name — and then removes it. Called after
/// [`overwrite_file`]: the bytes are already random; this takes down the metadata that would survive a plain delete (in the file
/// table and in the journal) with them. A link (either kind) is only renamed and removed: its target is never opened.
pub fn erase_name_and_delete(path: &Path) -> anyhow::Result<()> {
    let m = std::fs::symlink_metadata(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    let attrs = m.file_attributes();
    let (link, dir) = (attrs & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0, attrs & FILE_ATTRIBUTE_DIRECTORY.0 != 0);
    if !link && !dir {
        // size 0, all three times at the DOS epoch: the entry says nothing any more
        let h = open_write(path, FILE_FLAG_WRITE_THROUGH.0)?;
        let r = (|| -> anyhow::Result<()> {
            unsafe {
                SetFilePointerEx(h, 0, None, FILE_BEGIN)?;
                SetEndOfFile(h)?;
                SetFileTime(h, Some(&T_1980), Some(&T_1980), Some(&T_1980))?;
            }
            Ok(())
        })();
        let _ = unsafe { CloseHandle(h) };
        r?;
    }
    // three renames inside the same folder: each name it had is gone from the entry before the file goes
    let mut p = path.to_path_buf();
    for _ in 0..3 {
        let to = p.parent().unwrap_or(path).join(random_name());
        std::fs::rename(&p, &to).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        p = to;
    }
    if dir {
        // remove_dir on a junction or a folder symlink removes the link, never the target
        remove_dir_ro(&p).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))
    } else {
        std::fs::remove_file(&p).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))
    }
}

/// Every file under `root`, the largest first: they hold most of what must not come back, so they are overwritten first and a
/// cancel stops with them done, not with them waiting. Junctions and links to folders are not entered and not listed (the link
/// itself is erased by [`erase_dirs`]); a link to a file is listed as a file, and destroyed as a link. A folder that cannot be
/// read is logged and skipped: the files that could be listed are still destroyed.
pub fn shred_dir_tree(root: &Path) -> Vec<PathBuf> {
    let mut files: Vec<(u64, PathBuf)> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let entries = match std::fs::read_dir(&d) {
            Ok(e) => e,
            Err(e) => {
                log::info!("shred: {} not listed ({e})", d.display());
                continue;
            }
        };
        for e in entries.flatten() {
            let p = e.path();
            let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
            let attrs = m.file_attributes();
            if attrs & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
                if attrs & FILE_ATTRIBUTE_DIRECTORY.0 == 0 {
                    files.push((m.len(), p));
                }
            } else if m.is_dir() {
                stack.push(p);
            } else {
                files.push((m.len(), p));
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    files.into_iter().map(|(_, p)| p).collect()
}

/// The folders of a tree whose files are already gone ([`shred_dir_tree`] gave them): each renamed three times to a random name,
/// as [`erase_name_and_delete`] renames a file, then removed — the deepest first, `root` itself last. Folder links and junctions
/// are removed as links; their targets are never entered. A folder that cannot be removed (locked, or a file arrived in it after
/// its files were listed) is logged and left standing; the rest still go.
pub fn erase_dirs(root: &Path) -> anyhow::Result<()> {
    let mut stack = vec![root.to_path_buf()];
    let mut dirs: Vec<PathBuf> = Vec::new();
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d)? {
            let p = e?.path();
            let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
            let attrs = m.file_attributes();
            if attrs & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
                if attrs & FILE_ATTRIBUTE_DIRECTORY.0 != 0 {
                    dirs.push(p);
                }
            } else if m.is_dir() {
                stack.push(p);
            }
        }
        // this folder goes after its children in the list, so the reversed pass empties it before it is removed
        dirs.push(d);
    }
    for d in dirs.iter().rev() {
        let mut p = d.clone();
        for _ in 0..3 {
            let to = p.parent().unwrap_or(d).join(random_name());
            match std::fs::rename(&p, &to) {
                Ok(()) => p = to,
                Err(e) => {
                    log::info!("shred: {} not renamed ({e})", p.display());
                    break;
                }
            }
        }
        if let Err(e) = remove_dir_ro(&p) {
            log::info!("shred: {} not removed ({e})", p.display());
        }
    }
    Ok(())
}

/// `remove_dir`, clearing the read-only bit if that is what stops it (as a delete's fallback in `fastdelete` does).
fn remove_dir_ro(p: &Path) -> std::io::Result<()> {
    std::fs::remove_dir(p).or_else(|e| {
        let Ok(m) = std::fs::symlink_metadata(p) else { return Err(e) };
        let mut perm = m.permissions();
        if !perm.readonly() {
            return Err(e);
        }
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(p, perm)?;
        std::fs::remove_dir(p)
    })
}

/// The space of the volume that holds `path`.
pub struct FreeSpaceState {
    pub free_bytes: u64,
    pub total_bytes: u64,
}

/// Free and total bytes of the volume that holds `path` (`GetDiskFreeSpaceExW`).
pub fn free_space(path: &Path) -> anyhow::Result<FreeSpaceState> {
    // "C:" alone means the current folder on C:, not the volume: the root needs its backslash
    let s = path.to_string_lossy().to_string();
    let root = if s.len() == 2 && s.ends_with(':') { format!("{s}\\") } else { s };
    let w = wide(&root);
    let (mut free, mut total) = (0u64, 0u64);
    unsafe { GetDiskFreeSpaceExW(PCWSTR(w.as_ptr()), Some(&mut free), Some(&mut total), None) }.map_err(|e| anyhow::anyhow!("{root}: {e}"))?;
    Ok(FreeSpaceState { free_bytes: free, total_bytes: total })
}

/// The free space of a volume that a wipe never touches: whatever the pass is doing, the PC keeps room to work in.
pub const KEEP_FREE: u64 = 10 * 1024 * 1024 * 1024;

/// Removes the wipe's fill folder, however the wipe ended: a disk left filled would be worse than no wipe at all.
struct CleanUp(PathBuf);

impl Drop for CleanUp {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            log::warn!("wipe: {} not removed ({e})", self.0.display());
        }
    }
}

/// Fills the volume's free space with random data, `cipher /w`'s way, and then gives the space back: what it held — the remains
/// of deleted files — is overwritten. The free space is asked before every block, and the last [`KEEP_FREE`] bytes are never
/// taken. Returns the bytes written; they are deleted (not merely closed) before that, on error and cancel included.
pub fn wipe_free_space_hdd(volume_root: &Path, cancel: &AtomicBool, progress: &dyn Fn(u64, u64)) -> anyhow::Result<u64> {
    use std::os::windows::fs::OpenOptionsExt;
    // what the pass can write at most (a guide for the bar: other programs move the line while it runs)
    let total = free_space(volume_root)?.free_bytes.saturating_sub(KEEP_FREE);
    let folder = volume_root.join(".oxyplore-wipe");
    // a run that was killed left its files behind: they are cleared first, or the space they took would be missing from the pass
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(|e| anyhow::anyhow!("{}: {e}", folder.display()))?;
    // hidden, so nobody wonders about the folder of gigabytes while the wipe runs
    let w = wide(&folder);
    let _ = unsafe { SetFileAttributesW(PCWSTR(w.as_ptr()), FILE_FLAGS_AND_ATTRIBUTES(FILE_ATTRIBUTE_DIRECTORY.0 | FILE_ATTRIBUTE_HIDDEN.0)) };
    let clean = CleanUp(folder.clone());
    let mut written = 0u64;
    let mut buf = vec![0u8; BLOCK];
    // Every fill file stays open until the end, opened to be deleted when its handle closes: the scheduled task is ended
    // outright when the PC stops being idle (Task Scheduler terminates the process, no Drop runs), and Windows then closes the
    // handles and deletes the files by itself. Without it a killed pass left the disk full down to the hold until the next one.
    let mut open: Vec<std::fs::File> = Vec::new();
    let mut in_file = 0u64;
    let mut n = 0u32;
    loop {
        if cancel.load(Ordering::Relaxed) {
            anyhow::bail!("{}", crate::tr::tr("İptal edildi"));
        }
        let free = free_space(volume_root)?.free_bytes;
        // before every block: a block still has to fit above the hold, or the pass has reached its end
        if free <= KEEP_FREE + BLOCK as u64 {
            break;
        }
        random_fill(&mut buf)?;
        if open.is_empty() || in_file >= FILL_FILE {
            n += 1;
            in_file = 0;
            // FILE_FLAG_WRITE_THROUGH as in the file pass: the bytes are on the disk, not in a cache Windows might drop
            let p = folder.join(format!("fill-{n}"));
            // (DELETE access is what FILE_FLAG_DELETE_ON_CLOSE asks for)
            open.push(
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .access_mode(GENERIC_WRITE.0 | DELETE.0)
                    .custom_flags(FILE_FLAG_WRITE_THROUGH.0 | FILE_FLAG_DELETE_ON_CLOSE.0)
                    .open(p)
                    .map_err(|e| anyhow::anyhow!("{e}"))?,
            );
        }
        open.last_mut().expect("a fill file was just opened").write_all(&buf).map_err(|e| anyhow::anyhow!("{e}"))?;
        in_file += BLOCK as u64;
        written += BLOCK as u64;
        progress(written, total);
    }
    drop(open);
    drop(clean);
    Ok(written)
}

/// Tells an SSD to erase its unused cells now (`defrag <letter>: /L`, what Windows' own Optimize does for an SSD). Needs
/// administrator rights; only the scheduled task calls it. No console window over the desktop while it runs.
pub fn retrim(volume_letter: char) -> anyhow::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let letter = volume_letter.to_ascii_uppercase();
    let defrag = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows")).join(r"System32\defrag.exe");
    let out = std::process::Command::new(&defrag)
        .args([format!("{letter}:"), "/L".to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| anyhow::anyhow!("defrag: {e}"))?;
    anyhow::ensure!(out.status.success(), "defrag {letter}: /L: {}", String::from_utf8_lossy(&out.stderr).trim());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::sync::atomic::AtomicBool;

    fn dir(what: &str) -> PathBuf {
        // one folder per test: the tests run in parallel and each clears its own at the end
        let d = std::env::temp_dir().join(format!("rf-shred-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn stream_of(f: &Path, name: &str) -> OsString {
        let mut s = f.as_os_str().to_owned();
        s.push(":");
        s.push(name);
        s
    }

    /// A file is overwritten from end to end: the size stands, the bytes are new, and they are not a plain zero fill (an
    /// all-zero pass would tell a controller there is nothing worth keeping).
    #[test]
    fn a_file_is_overwritten_end_to_end() {
        let d = dir("overwritten");
        let f = d.join("üzerine yazılacak dosya.txt");
        let body = vec![b'A'; 3 * BLOCK + 17];
        std::fs::write(&f, &body).unwrap();
        let last = std::cell::Cell::new(0u64);
        overwrite_file(&f, &AtomicBool::new(false), &|n| {
            assert!(n > last.get(), "progress goes forward");
            last.set(n);
        })
        .unwrap();
        assert_eq!(last.get() as usize, body.len(), "the last report is the whole file");
        let got = std::fs::read(&f).unwrap();
        assert_eq!(got.len(), body.len());
        assert_ne!(got, body);
        assert!(got.iter().any(|&b| b != 0));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The size, the dates and the name go with the data: after erasure the file is gone, and its folder holds no leftover name.
    #[test]
    fn the_name_is_erased_and_the_file_is_gone() {
        let d = dir("erased");
        let f = d.join("eski ad.txt");
        std::fs::write(&f, "ıssız bir ören yeridir").unwrap();
        erase_name_and_delete(&f).unwrap();
        assert!(!f.exists());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A tree is listed largest first, a link is never followed, and once its files are erased the folders go too — a link as a
    /// link, its target untouched.
    #[test]
    fn a_tree_goes_largest_first_and_links_stay_links() {
        let d = dir("tree");
        let tree = d.join("ağaç");
        let keep = d.join("korunacak");
        std::fs::create_dir_all(tree.join("alt")).unwrap();
        std::fs::create_dir_all(&keep).unwrap();
        std::fs::write(keep.join("önemli.txt"), b"dokunma").unwrap();
        std::fs::write(tree.join("küçük.txt"), vec![b'x'; 100]).unwrap();
        std::fs::write(tree.join("büyük.bin"), vec![b'y'; 9_000]).unwrap();
        std::fs::write(tree.join("alt").join("orta.txt"), vec![b'z'; 900]).unwrap();
        // a junction inside the tree pointing at the folder that must survive (no admin needed)
        let j = tree.join("bağlantı");
        let st = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&j).arg(&keep).output().unwrap();
        assert!(st.status.success(), "{}", String::from_utf8_lossy(&st.stderr));
        let files = shred_dir_tree(&tree);
        let names = files.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(names, vec!["büyük.bin".to_string(), "orta.txt".to_string(), "küçük.txt".to_string()], "the largest first");
        for f in &files {
            overwrite_file(f, &AtomicBool::new(false), &|_| {}).unwrap();
            erase_name_and_delete(f).unwrap();
        }
        erase_dirs(&tree).unwrap();
        assert!(!tree.exists());
        assert_eq!(std::fs::read(keep.join("önemli.txt")).unwrap(), b"dokunma", "the junction's target survives");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A named stream (what the download mark and old thumbnails live in) is overwritten too.
    #[test]
    fn a_named_stream_is_overwritten_too() {
        let d = dir("stream");
        let f = d.join("akış.txt");
        std::fs::write(&f, "içerik").unwrap();
        // (a volume without streams, FAT or a RAM disk: nothing to check)
        if std::fs::write(stream_of(&f, "gizli"), "eski sır").is_ok() {
            overwrite_file(&f, &AtomicBool::new(false), &|_| {}).unwrap();
            let got = std::fs::read(stream_of(&f, "gizli")).unwrap();
            assert_ne!(got, "eski sır".as_bytes());
            assert!(got.iter().any(|&b| b != 0));
            assert_eq!(got.len(), "eski sır".len(), "the stream keeps its size");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
