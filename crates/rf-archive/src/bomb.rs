//! Archive bombs: a small archive that unpacks to far more than the drive holds (a file of 4 TB of zeros compresses to a few
//! MB; a ZIP whose entries all point to the same compressed data multiplies it without any real compression).
//!
//! Two checks, each ending in a question to the user ([`Options::confirm`](crate::Options::confirm)), never in a silent refusal:
//! * before writing anything ([`inspect`]): ZIP entries that overlap (the "better zip bomb"), a declared size larger than the
//!   free space of the destination drive, or a ratio of declared size to archive size that only such a bomb reaches;
//! * while writing (`Guard`), for the formats that declare nothing (compressed tar streams, `.gz`, `.xz`…) and for headers that
//!   lie: about every gigabyte written, the ratio to the archive's size and the free space left.
//!
//! Without a way to ask (`confirm` absent), a danger stops the extraction.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::Result;

/// Written / archive size above which an archive is taken for a bomb (deflate tops out near 1 000:1 on zeros; real data, even
/// logs, stays well under 100:1), once this much is written.
const RATIO: u64 = 500;
const RATIO_FROM: u64 = 8 << 30;
/// Free space under which the extraction asks before going on.
const KEEP_FREE: u64 = 2 << 30;
/// How often (bytes written) the guard looks.
const STEP: u64 = 1 << 30;

/// What looks wrong with an archive, in the user's words (a question follows it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Danger(pub String);

/// The question asked about a [`Danger`]: `true` = go on.
#[derive(Clone)]
pub struct Confirm(pub std::sync::Arc<dyn Fn(&Danger) -> bool + Send + Sync>);

impl std::fmt::Debug for Confirm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Confirm")
    }
}

/// Returned (inside `anyhow::Error`) when the user, asked about a danger, chose to stop (or could not be asked).
#[derive(Debug, Clone)]
pub struct Stopped(pub Danger);

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.0)
    }
}
impl std::error::Error for Stopped {}

/// A size for a sentence: "4.0 TB", "812 MB".
pub fn human(n: u64) -> String {
    let units = [(1u64 << 40, crate::tr::tr("TB")), (1 << 30, crate::tr::tr("GB")), (1 << 20, crate::tr::tr("MB")), (1 << 10, crate::tr::tr("KB"))];
    for (size, unit) in units {
        if n >= size {
            return format!("{:.1} {unit}", n as f64 / size as f64);
        }
    }
    format!("{n} {}", crate::tr::tr("bytes"))
}

/// Free space for the current user on the drive of `dir` (or of its nearest existing parent).
pub fn free_space(dir: &Path) -> Option<u64> {
    let mut d = dir.to_path_buf();
    while !d.exists() {
        d = d.parent()?.to_path_buf();
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let w: Vec<u16> = d.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let mut free = 0u64;
        // SAFETY: a NUL-terminated path and a valid out pointer
        let ok = unsafe { windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(windows::core::PCWSTR(w.as_ptr()), Some(&mut free), None, None) };
        ok.is_ok().then_some(free)
    }
    #[cfg(not(windows))]
    {
        let _ = d;
        None
    }
}

/// Looks at `archive` before extracting it into `dest`: `Some` when it shows the marks of a bomb. Reads only what the format
/// keeps in its directory (nothing for a compressed tar stream: the guard watches those while writing).
pub fn inspect(archive: &Path, dest: &Path, opts: &crate::Options) -> Option<Danger> {
    if !crate::lists_cheaply(archive) {
        return None;
    }
    if overlapping_zip(archive) {
        return Some(Danger(crate::tr::tr("Several entries of this archive point to the same data: it is built as an archive bomb, which unpacks to far more than it holds and can fill the drive.").to_string()));
    }
    let entries = crate::list_with(archive, opts).ok()?;
    let declared: u64 = entries.iter().map(|e| e.size).fold(0u64, u64::saturating_add);
    let packed = std::fs::metadata(archive).map(|m| m.len()).unwrap_or(0).max(1);
    if let Some(free) = free_space(dest) {
        if declared > free {
            return Some(Danger(
                crate::tr::tr("Once extracted, this archive takes {size}, but the drive has only {free} free.")
                    .replace("{size}", &human(declared))
                    .replace("{free}", &human(free)),
            ));
        }
    }
    if declared >= RATIO_FROM && declared / packed >= RATIO {
        return Some(Danger(
            crate::tr::tr("This archive of {packed} unpacks to {size}, {ratio} times its size: only an archive bomb (a file of zeros, for instance) is compressed that much.")
                .replace("{packed}", &human(packed))
                .replace("{size}", &human(declared))
                .replace("{ratio}", &(declared / packed).to_string()),
        ));
    }
    None
}

/// Whether two entries of a ZIP share compressed data (their local headers start inside another entry's data, or at the same
/// place): how the "better zip bomb" multiplies one compressed block into thousands of files.
fn overlapping_zip(archive: &Path) -> bool {
    if !matches!(crate::kind_of(archive), Some(crate::Kind::Zip)) {
        return false;
    }
    let Ok(f) = crate::open_source(archive) else { return false };
    let Ok(mut za) = zip::ZipArchive::new(std::io::BufReader::new(f)) else { return false };
    let mut spans: Vec<(u64, u64)> = Vec::with_capacity(za.len());
    for i in 0..za.len() {
        let Ok(e) = za.by_index_raw(i) else { return false };
        if e.compressed_size() == 0 {
            continue;
        }
        spans.push((e.header_start(), e.header_start().saturating_add(30).saturating_add(e.compressed_size())));
    }
    spans.sort_unstable();
    spans.windows(2).any(|w| w[1].0 < w[0].1)
}

/// Asks `confirm` about `d` (stops when there is no one to ask).
pub(crate) fn ask(confirm: Option<&Confirm>, d: Danger) -> Result<()> {
    match confirm {
        Some(c) if (c.0)(&d) => Ok(()),
        _ => Err(Stopped(d).into()),
    }
}

/// Watches an extraction while it writes (see the module docs). Shared by the threads that write.
pub(crate) struct Guard {
    packed: u64,
    dest: PathBuf,
    confirm: Option<Confirm>,
    next: AtomicU64,
    /// The user's answers: the ratio was accepted, the low free space was accepted.
    accepted: Mutex<(bool, bool)>,
}

impl Guard {
    pub(crate) fn new(archive: &Path, dest: &Path, confirm: Option<Confirm>) -> Guard {
        let packed = std::fs::metadata(archive).map(|m| m.len()).unwrap_or(0).max(1);
        Guard { packed, dest: dest.to_path_buf(), confirm, next: AtomicU64::new(STEP), accepted: Mutex::new((false, false)) }
    }

    /// Whether [`Self::check`] would look now (a step was reached).
    pub(crate) fn due(&self, written: u64) -> bool {
        written >= self.next.load(Ordering::Relaxed)
    }

    /// `written`: all the bytes the extraction wrote so far. Cheap until the next step is reached.
    pub(crate) fn check(&self, written: u64) -> Result<()> {
        if written < self.next.load(Ordering::Relaxed) {
            return Ok(());
        }
        // one thread at a time asks; the others wait for its answer
        let mut acc = self.accepted.lock().unwrap_or_else(|p| p.into_inner());
        if written < self.next.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.next.store(written + STEP, Ordering::Relaxed);
        if !acc.0 && written >= RATIO_FROM && written / self.packed >= RATIO {
            ask(
                self.confirm.as_ref(),
                Danger(
                    crate::tr::tr("The extraction has already written {size} from an archive of {packed} ({ratio} times its size): it may be an archive bomb that would fill the drive.")
                        .replace("{size}", &human(written))
                        .replace("{packed}", &human(self.packed))
                        .replace("{ratio}", &(written / self.packed).to_string()),
                ),
            )?;
            acc.0 = true;
        }
        if !acc.1 {
            if let Some(free) = free_space(&self.dest) {
                if free < KEEP_FREE {
                    ask(
                        self.confirm.as_ref(),
                        Danger(crate::tr::tr("The drive has only {free} free left and the extraction is still writing.").replace("{free}", &human(free))),
                    )?;
                    acc.1 = true;
                }
            }
        }
        Ok(())
    }
}
