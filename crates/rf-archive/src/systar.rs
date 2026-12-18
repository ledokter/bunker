//! Extraction through Windows' own `tar.exe` (libarchive, in System32), for archives of many small files.
//!
//! WHY (measured on 2026-12-18, 20 000 small text files, Defender on): writing a file costs about 1.8 ms to any ordinary
//! program (BUNKER, 7-Zip, PowerShell, and `tar.exe` itself copied to another folder: 39 s), because the real-time protection
//! scans what it writes one file at a time for the whole machine; more threads or more processes do not change it. The
//! `tar.exe` of System32 is scanned more lightly: 14.6 s. Our engine is faster for big members (0.8 s against 1.6 s for 300 MB),
//! so an extraction goes through here only when the cost model below expects it to be faster ([`worth_it`]). Every file is
//! still scanned by the protection: nothing is excluded or turned off.
//!
//! What BUNKER's own extraction guarantees and `tar.exe` would not are kept by when it is used: a password, a selection of
//! members or a byte limit go through our engine; so does an extraction into a folder that already holds something (tar would
//! write over existing files; here it runs with `-k`, and only into a folder made empty for it). Member names were checked by
//! our listing when the format has one (`sanitize`); libarchive itself refuses `..` and absolute paths and never writes through a
//! link. Pause suspends the process; Cancel ends it and removes the member it was writing.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};

use super::{ArchiveEntry, Cancelled, ExtractStats, Kind, Progress};

/// The system's tar, when there is one (Windows 10 1803 and later).
pub(crate) fn tar_exe() -> Option<PathBuf> {
    if std::env::var_os("BUNKER_NO_SYSTAR").is_some() {
        return None;
    }
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let p = root.join("System32").join("tar.exe");
    p.is_file().then_some(p)
}

/// The formats libarchive reads that we hand over (the others stay with our engine).
pub(crate) fn handles(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Zip | Kind::SevenZ | Kind::Rar | Kind::Tar | Kind::TarGz | Kind::TarXz | Kind::TarBz2 | Kind::TarZst | Kind::Iso | Kind::Cab | Kind::Cpio | Kind::Xar | Kind::Lzh
    )
}

/// Whether `tar.exe` is expected to be faster than our engine for these members: the time per file written (the protection's
/// scan) is what it saves, the decoding of big members what it loses. Measured on this kind of machine: ours ≈ 1.8 ms a file +
/// 1 GB/s, tar ≈ 0.75 ms a file + 250 MB/s. Without a listing (a compressed tar stream) the members are unknown: tar is taken.
pub(crate) fn worth_it(entries: Option<&[ArchiveEntry]>) -> bool {
    let Some(entries) = entries else { return true };
    if entries.iter().any(|e| e.encrypted) {
        return false;
    }
    let files = entries.iter().filter(|e| !e.is_dir).count() as f64;
    let bytes = entries.iter().map(|e| e.size).sum::<u64>() as f64;
    let ours = files * 1.8e-3 + bytes / 1.0e9;
    let tar = files * 0.75e-3 + bytes / 2.5e8;
    files >= 200.0 && tar < ours * 0.9
}

/// [`worth_it`] for a compressed tar, from its first members (it cannot be listed without decoding all of it): `complete`
/// when the sample reached the end, and then decided exactly (a small archive stays with our engine). Otherwise tar is
/// taken: the start of a stream says nothing of the rest (a project with its four big files first, then 20 000 small
/// ones: judged on its start, it went to our engine and took 38 s instead of 16), and on big members of a gzip / xz
/// stream tar is as fast as we are, the decoding being one thread for both (600 MB: 0.64 s against 0.78 s).
pub(crate) fn worth_it_sampled(files: u64, bytes: u64, complete: bool) -> bool {
    if !complete {
        return true;
    }
    let ours = files as f64 * 1.8e-3 + bytes as f64 / 1.0e9;
    let tar = files as f64 * 0.75e-3 + bytes as f64 / 2.5e8;
    files >= 200 && tar < ours * 0.9
}

/// Whether `dest` is a folder that holds nothing (or does not exist yet): where tar cannot write over anything.
pub(crate) fn fresh(dest: &Path) -> bool {
    match std::fs::read_dir(dest) {
        Ok(mut rd) => rd.next().is_none(),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetProcessIoCounters(process: isize, counters: *mut IoCounters) -> i32;
}

#[cfg(windows)]
#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtSuspendProcess(process: isize) -> i32;
    fn NtResumeProcess(process: isize) -> i32;
}

#[repr(C)]
#[derive(Default)]
#[allow(dead_code)]
struct IoCounters {
    read_ops: u64,
    write_ops: u64,
    other_ops: u64,
    read_bytes: u64,
    write_bytes: u64,
    other_bytes: u64,
}

/// What came out of a run of tar.
pub(crate) enum Outcome {
    Done(ExtractStats),
    /// It could not read this archive and wrote nothing: our engine does it instead.
    Refused,
}

/// Extracts `archive` into `dest` (empty or missing) with `tar.exe`. `total` is what the members add up to when the listing
/// told it (the progress then counts written bytes), else 0 (it counts the archive's bytes tar has read).
pub(crate) fn extract(
    tar: &Path,
    archive: &Path,
    dest: &Path,
    total: u64,
    pause: Option<&std::sync::atomic::AtomicBool>,
    progress: &mut dyn FnMut(Progress),
    cancelled: &dyn Fn() -> bool,
) -> Result<Outcome> {
    std::fs::create_dir_all(dest).with_context(|| crate::tr::tr("Could not create the folder: {path}").replace("{path}", &dest.display().to_string()))?;
    let archive_len = std::fs::metadata(archive).map(|m| m.len()).unwrap_or(0).max(1);
    let mut cmd = Command::new(tar);
    // -k: never write over a file (the folder is empty, but an archive can hold one name twice)
    cmd.arg("-x").arg("-v").arg("-k").arg("-f").arg(archive).arg("-C").arg(dest);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().with_context(|| format!("{}", tar.display()))?;
    // `-v` names each member on stderr as it begins it ("x name"); the last one is the one being written
    let state = Arc::new(Mutex::new((0u64, String::new(), Vec::<String>::new())));
    let reader = {
        let state = state.clone();
        let err = child.stderr.take().expect("piped stderr");
        std::thread::spawn(move || {
            for line in BufReader::new(err).split(b'\n').map_while(Result::ok) {
                let line = String::from_utf8_lossy(&line).trim_end_matches('\r').to_string();
                let mut s = state.lock().unwrap();
                if let Some(name) = line.strip_prefix("x ") {
                    // (folders are named too, with a final slash: not counted as files)
                    if !name.ends_with('/') {
                        s.0 += 1;
                    }
                    s.1 = name.to_string();
                } else if !line.trim().is_empty() {
                    s.2.push(line);
                }
            }
        })
    };
    #[cfg(windows)]
    let handle = {
        use std::os::windows::io::AsRawHandle;
        child.as_raw_handle() as isize
    };
    let mut suspended = false;
    let status = loop {
        if let Some(st) = child.try_wait()? {
            break Some(st);
        }
        let paused = pause.is_some_and(|p| p.load(std::sync::atomic::Ordering::Relaxed));
        #[cfg(windows)]
        // SAFETY: the handle is the child's, alive until `child` is dropped
        unsafe {
            if paused && !suspended {
                NtSuspendProcess(handle);
                suspended = true;
            } else if !paused && suspended {
                NtResumeProcess(handle);
                suspended = false;
            }
        }
        #[cfg(not(windows))]
        let _ = (paused, &mut suspended);
        if cancelled() {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        let mut io = IoCounters::default();
        #[cfg(windows)]
        // SAFETY: as above; `io` is a correctly sized struct
        unsafe {
            GetProcessIoCounters(handle, &mut io);
        }
        // the archive-bomb watch (tar is suspended while the user is asked)
        if let Some(g) = crate::guard().filter(|g| g.due(io.write_bytes)) {
            #[cfg(windows)]
            // SAFETY: as above
            unsafe {
                NtSuspendProcess(handle);
            }
            let r = g.check(io.write_bytes);
            #[cfg(windows)]
            // SAFETY: as above
            unsafe {
                NtResumeProcess(handle);
            }
            if let Err(e) = r {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(e);
            }
        }
        let current = state.lock().unwrap().1.clone();
        let (done, all) = if total > 0 { (io.write_bytes.min(total), total) } else { (io.read_bytes.min(archive_len), archive_len) };
        progress(Progress { done_bytes: done, total_bytes: all, current });
        std::thread::sleep(Duration::from_millis(50));
    };
    let _ = reader.join();
    let (files, last, errors) = {
        let s = state.lock().unwrap();
        (s.0, s.1.clone(), s.2.clone())
    };
    let Some(status) = status else {
        // the member it was writing is not whole
        if !last.is_empty() {
            if let Ok(Some(rel)) = super::sanitize(&last) {
                let _ = std::fs::remove_file(dest.join(rel));
            }
        }
        return Err(Cancelled.into());
    };
    if !status.success() {
        if files == 0 && fresh(dest) {
            log_refusal(&errors);
            return Ok(Outcome::Refused);
        }
        let why = errors.iter().rev().find(|l| !l.is_empty()).cloned().unwrap_or_else(|| format!("tar.exe: {status}"));
        anyhow::bail!("{}", crate::tr::tr("The archive is damaged or only partly downloaded; try downloading it again. (Detail: {what})").replace("{what}", &why));
    }
    let written = written_bytes(dest);
    progress(Progress { done_bytes: total.max(written), total_bytes: total.max(written), current: String::new() });
    Ok(Outcome::Done(ExtractStats { files, dirs: 0, bytes: written, renamed: 0, skipped: 0 }))
}

fn log_refusal(errors: &[String]) {
    if let Some(e) = errors.first() {
        eprintln!("tar.exe refused the archive: {e}");
    }
}

/// Bytes of the files under `dir` (the stats of a run of tar).
fn written_bytes(dir: &Path) -> u64 {
    let mut n = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => stack.push(e.path()),
                Ok(_) => n += e.metadata().map(|m| m.len()).unwrap_or(0),
                Err(_) => {}
            }
        }
    }
    n
}
