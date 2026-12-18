//! More archive formats, read with our own code (pure Rust, no program or library of the system): cpio (new ASCII, old ASCII and
//! binary), ar (Unix archives, Debian packages `.deb`), rpm, xar (macOS installer packages `.pkg`, `.xip`), cab (Windows
//! cabinets) and lzh / lha; and the old Unix `compress` stream (`.Z`).
//!
//! Every container goes through [`walk`]: its members one after another, each with its data as a stream when the caller asks
//! for it (an extraction), so listing and extracting share one parser and the extraction rules of `Extractor` (names checked,
//! never overwrite, links skipped, size limit, cancel and pause) apply to these formats as to the others.

use std::cell::Cell;
use std::collections::HashMap;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

use super::Kind;

/// One member of a container.
#[derive(Debug, Clone, Default)]
pub(crate) struct Member {
    pub name: String,
    pub size: u64,
    /// Bytes it takes in the archive, 0 when the format does not say.
    pub packed: u64,
    pub is_dir: bool,
    /// A symbolic or hard link, a device, a pipe: listed, never written.
    pub is_special: bool,
    pub mtime: Option<SystemTime>,
}

/// What [`walk`] gives each member: its data when it was asked for (`None` when listing, or for a folder / link).
pub(crate) type Visit<'a> = dyn FnMut(&Member, Option<&mut dyn Read>) -> Result<()> + 'a;

/// The containers this module reads.
pub(crate) fn is_container(kind: Kind) -> bool {
    matches!(kind, Kind::Cpio | Kind::Ar | Kind::Rpm | Kind::Xar | Kind::Cab | Kind::Lzh)
}

/// Goes through the members of `path` in archive order. `data`: whether `visit` gets each file's content (an extraction) or
/// only the member (a listing, which then skips the data without decoding it where the format allows). `counter` counts the
/// archive bytes read, for the progress.
pub(crate) fn walk(kind: Kind, path: &Path, counter: Rc<Cell<u64>>, data: bool, visit: &mut Visit) -> Result<()> {
    let f = super::open_source(path).with_context(|| crate::tr::tr("Could not open the archive: {path}").replace("{path}", &path.display().to_string()))?;
    match kind {
        Kind::Cpio => cpio(&mut BufReader::with_capacity(super::CHUNK, Counted { inner: f, n: counter }), data, visit),
        Kind::Ar => ar(&mut BufReader::with_capacity(super::CHUNK, Counted { inner: f, n: counter }), data, visit),
        Kind::Rpm => rpm(BufReader::with_capacity(super::CHUNK, Counted { inner: f, n: counter }), data, visit),
        Kind::Xar => xar(Counted { inner: f, n: counter }, data, visit),
        Kind::Cab => cab(Counted { inner: f, n: counter }, data, visit),
        Kind::Lzh => lzh(path, counter, data, visit),
        _ => unreachable!("not a container of this module"),
    }
}

/// A reader that counts what goes through it (also when it seeks: what is skipped counts as read, for the progress).
struct Counted<R> {
    inner: R,
    n: Rc<Cell<u64>>,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let k = self.inner.read(buf)?;
        self.n.set(self.n.get() + k as u64);
        Ok(k)
    }
}

/// [`Counted`] for a reader that must be `Send`.
struct SendCounted<R> {
    inner: R,
    n: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

impl<R: Read> Read for SendCounted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let k = self.inner.read(buf)?;
        self.n.fetch_add(k as u64, std::sync::atomic::Ordering::Relaxed);
        Ok(k)
    }
}

impl<R: Seek> Seek for Counted<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let p = self.inner.seek(pos)?;
        self.n.set(p);
        Ok(p)
    }
}

fn unix_time(secs: u64) -> Option<SystemTime> {
    (secs > 0).then(|| UNIX_EPOCH + Duration::from_secs(secs))
}

/// Reads and drops `n` bytes.
fn skip(r: &mut dyn Read, n: u64) -> Result<()> {
    let got = io::copy(&mut r.take(n), &mut io::sink())?;
    if got != n {
        bail!(crate::tr::tr("The archive is damaged or only partly downloaded; try downloading it again. (Detail: {what})").replace("{what}", "truncated"));
    }
    Ok(())
}

fn truncated() -> anyhow::Error {
    anyhow::anyhow!(crate::tr::tr("The archive is damaged or only partly downloaded; try downloading it again. (Detail: {what})").replace("{what}", "truncated"))
}

fn damaged(what: &str) -> anyhow::Error {
    anyhow::anyhow!(crate::tr::tr("The archive is damaged or only partly downloaded; try downloading it again. (Detail: {what})").replace("{what}", what))
}

/// Gives `visit` one file member with its data limited to `size` bytes, then reads past whatever it left.
fn file_member(r: &mut dyn Read, m: &Member, data: bool, visit: &mut Visit) -> Result<()> {
    let mut t = r.take(m.size);
    if data && !m.is_dir && !m.is_special {
        visit(m, Some(&mut t))?;
    } else {
        visit(m, None)?;
    }
    let left = t.limit();
    if left > 0 {
        skip(&mut t, left)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- cpio

const S_IFMT: u32 = 0o170000;
const S_IFDIR: u32 = 0o040000;
const S_IFREG: u32 = 0o100000;

fn hex(b: &[u8]) -> Result<u64> {
    u64::from_str_radix(std::str::from_utf8(b).map_err(|_| damaged("cpio header"))?, 16).map_err(|_| damaged("cpio header"))
}

fn oct(b: &[u8]) -> Result<u64> {
    let s = std::str::from_utf8(b).map_err(|_| damaged("header"))?.trim_matches(|c: char| c == ' ' || c == '\0');
    if s.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(s, 8).map_err(|_| damaged("header"))
}

fn cpio_name(r: &mut dyn Read, len: usize) -> Result<String> {
    if len > 64 * 1024 {
        return Err(damaged("cpio name"));
    }
    let mut n = vec![0u8; len];
    r.read_exact(&mut n).map_err(|_| truncated())?;
    while n.last() == Some(&0) {
        n.pop();
    }
    let s = String::from_utf8_lossy(&n).into_owned();
    Ok(s.strip_prefix("./").map(str::to_string).unwrap_or(s))
}

fn cpio_member(name: String, mode: u32, size: u64, mtime: u64) -> Member {
    let kind = mode & S_IFMT;
    Member {
        name,
        size: if kind == S_IFREG || kind == 0 { size } else { 0 },
        packed: size,
        is_dir: kind == S_IFDIR,
        is_special: kind != S_IFREG && kind != S_IFDIR && kind != 0,
        mtime: unix_time(mtime),
    }
}

/// A cpio stream: the new ASCII format (`070701`, `070702`: Linux initramfs, rpm payloads), the old ASCII one (`070707`) and
/// the old binary one, either byte order.
pub(crate) fn cpio(r: &mut dyn Read, data: bool, visit: &mut Visit) -> Result<()> {
    cpio_with(r, None, data, visit)
}

/// [`cpio`], with the members an rpm header describes for its "stripped" cpio (`07070X` + an index into them: rpm 4.12 and
/// later keep names, sizes, modes and times only in the header).
fn cpio_with(r: &mut dyn Read, stripped: Option<&[Member]>, data: bool, visit: &mut Visit) -> Result<()> {
    let mut members = 0u64;
    loop {
        let mut magic = [0u8; 6];
        match r.read_exact(&mut magic[..2]) {
            Ok(()) => {}
            // (a stream that simply ends where a header would start: some writers leave out the trailer)
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof && members > 0 => return Ok(()),
            Err(_) => return Err(truncated()),
        }
        let (m, pad) = if magic[..2] == [0xc7, 0x71] || magic[..2] == [0x71, 0xc7] {
            // old binary: 26 bytes, 16-bit words in the writer's byte order
            let le = magic[0] == 0xc7;
            let mut h = [0u8; 24];
            r.read_exact(&mut h).map_err(|_| truncated())?;
            let w = |i: usize| -> u32 { if le { u16::from_le_bytes([h[i], h[i + 1]]) as u32 } else { u16::from_be_bytes([h[i], h[i + 1]]) as u32 } };
            let mode = w(4);
            let mtime = (w(14) as u64) << 16 | w(16) as u64;
            let namesize = w(18) as usize;
            let size = (w(20) as u64) << 16 | w(22) as u64;
            let name = cpio_name(r, namesize)?;
            if namesize % 2 == 1 {
                skip(r, 1)?;
            }
            (cpio_member(name, mode, size, mtime), 2u64)
        } else {
            r.read_exact(&mut magic[2..]).map_err(|_| truncated())?;
            match &magic {
                b"070701" | b"070702" => {
                    let mut h = [0u8; 104];
                    r.read_exact(&mut h).map_err(|_| truncated())?;
                    let f = |i: usize| hex(&h[i * 8..i * 8 + 8]);
                    let mode = f(1)? as u32;
                    let mtime = f(5)?;
                    let size = f(6)?;
                    let namesize = f(11)? as usize;
                    let name = cpio_name(r, namesize)?;
                    // header (110) + name padded to 4
                    let used = (110 + namesize) % 4;
                    if used != 0 {
                        skip(r, (4 - used) as u64)?;
                    }
                    (cpio_member(name, mode, size, mtime), 4u64)
                }
                b"07070X" => {
                    let mut h = [0u8; 8];
                    r.read_exact(&mut h).map_err(|_| truncated())?;
                    let i = hex(&h)? as usize;
                    // 6 + 8 bytes of header, padded to 4
                    skip(r, 2)?;
                    let m = stripped.and_then(|l| l.get(i)).cloned().ok_or_else(|| damaged("rpm file index"))?;
                    (m, 4u64)
                }
                b"070707" => {
                    let mut h = [0u8; 70];
                    r.read_exact(&mut h).map_err(|_| truncated())?;
                    let mode = oct(&h[12..18])? as u32;
                    let mtime = oct(&h[42..53])?;
                    let namesize = oct(&h[53..59])? as usize;
                    let size = oct(&h[59..70])?;
                    let name = cpio_name(r, namesize)?;
                    (cpio_member(name, mode, size, mtime), 1u64)
                }
                _ => {
                    if members == 0 {
                        bail!(crate::tr::tr("This file is not an archive, or its start is damaged."));
                    }
                    return Err(damaged("cpio header"));
                }
            }
        };
        if m.name == "TRAILER!!!" {
            return Ok(());
        }
        members += 1;
        // the data's own bytes (a link's target is its data)
        let stored = m.packed;
        let mut t = r.take(stored);
        if data && !m.is_dir && !m.is_special {
            visit(&m, Some(&mut t))?;
        } else {
            visit(&m, None)?;
        }
        let left = t.limit();
        if left > 0 {
            skip(&mut t, left)?;
        }
        let used = stored % pad;
        if used != 0 {
            skip(r, pad - used)?;
        }
    }
}

// ---------------------------------------------------------------- ar (and .deb)

/// A Unix `ar` archive: Debian packages (`.deb`: debian-binary, control.tar.*, data.tar.*), static libraries. GNU long names
/// (`//` table, `/123`) and BSD ones (`#1/17`) are read; the symbol tables are left out.
pub(crate) fn ar(r: &mut dyn Read, data: bool, visit: &mut Visit) -> Result<()> {
    let mut magic = [0u8; 8];
    r.read_exact(&mut magic).map_err(|_| truncated())?;
    if &magic != b"!<arch>\n" {
        bail!(crate::tr::tr("This file is not an archive, or its start is damaged."));
    }
    let mut long_names: Vec<u8> = Vec::new();
    loop {
        let mut h = [0u8; 60];
        match r.read_exact(&mut h[..1]) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(_) => return Err(truncated()),
        }
        // (members start on even offsets: a padding byte may come first)
        if h[0] == b'\n' {
            match r.read_exact(&mut h[..1]) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
                Err(_) => return Err(truncated()),
            }
        }
        r.read_exact(&mut h[1..]).map_err(|_| truncated())?;
        if &h[58..60] != b"`\n" {
            return Err(damaged("ar header"));
        }
        let raw = String::from_utf8_lossy(&h[..16]).trim_end().to_string();
        let mtime = std::str::from_utf8(&h[16..28]).ok().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
        let mode = oct(&h[40..48]).unwrap_or(0o100644) as u32;
        let mut size: u64 = std::str::from_utf8(&h[48..58]).ok().and_then(|s| s.trim().parse().ok()).ok_or_else(|| damaged("ar size"))?;
        let name = if raw == "/" || raw == "/SYM64/" || raw == "__.SYMDEF" || raw == "__.SYMDEF SORTED" {
            // symbol table
            skip(r, size)?;
            if size % 2 == 1 {
                let _ = skip(r, 1);
            }
            continue;
        } else if raw == "//" {
            if size > 16 << 20 {
                return Err(damaged("ar names"));
            }
            long_names = vec![0u8; size as usize];
            r.read_exact(&mut long_names).map_err(|_| truncated())?;
            if size % 2 == 1 {
                let _ = skip(r, 1);
            }
            continue;
        } else if let Some(len) = raw.strip_prefix("#1/").and_then(|n| n.parse::<u64>().ok()) {
            if len > size || len > 64 * 1024 {
                return Err(damaged("ar name"));
            }
            let mut n = vec![0u8; len as usize];
            r.read_exact(&mut n).map_err(|_| truncated())?;
            size -= len;
            while n.last() == Some(&0) {
                n.pop();
            }
            String::from_utf8_lossy(&n).into_owned()
        } else if let Some(off) = raw.strip_prefix('/').and_then(|n| n.parse::<usize>().ok()) {
            let rest = long_names.get(off..).ok_or_else(|| damaged("ar name"))?;
            let end = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
            String::from_utf8_lossy(&rest[..end]).trim_end_matches('/').to_string()
        } else {
            raw.trim_end_matches('/').to_string()
        };
        let m = Member { name, size, packed: size, is_dir: false, is_special: mode & S_IFMT != S_IFREG && mode & S_IFMT != 0, mtime: unix_time(mtime) };
        file_member(r, &m, data, visit)?;
        if size % 2 == 1 {
            // (the last member may end without its padding byte)
            let mut b = [0u8; 1];
            let _ = r.read(&mut b)?;
        }
    }
}

// ---------------------------------------------------------------- rpm

/// An rpm package: the lead, the signature and main headers are passed over, then the payload (a cpio stream compressed with
/// gzip, xz, zstd, bzip2 or lzma, told by its first bytes) is read as cpio.
pub(crate) fn rpm<R: Read + 'static>(mut r: BufReader<R>, data: bool, visit: &mut Visit) -> Result<()> {
    let mut lead = [0u8; 96];
    r.read_exact(&mut lead).map_err(|_| truncated())?;
    if lead[..4] != [0xed, 0xab, 0xee, 0xdb] {
        bail!(crate::tr::tr("This file is not an archive, or its start is damaged."));
    }
    let mut files = Vec::new();
    // the signature header (padded to 8 bytes), then the main one, which lists the files
    for main in [false, true] {
        let mut h = [0u8; 16];
        r.read_exact(&mut h).map_err(|_| truncated())?;
        if h[..3] != [0x8e, 0xad, 0xe8] {
            return Err(damaged("rpm header"));
        }
        let nindex = u32::from_be_bytes([h[8], h[9], h[10], h[11]]) as usize;
        let hsize = u32::from_be_bytes([h[12], h[13], h[14], h[15]]) as usize;
        if nindex > 1 << 16 || hsize > 256 << 20 {
            return Err(damaged("rpm header"));
        }
        if !main {
            let len = (nindex * 16 + hsize) as u64;
            skip(&mut r, len)?;
            if len % 8 != 0 {
                skip(&mut r, 8 - len % 8)?;
            }
            continue;
        }
        let mut index = vec![0u8; nindex * 16];
        r.read_exact(&mut index).map_err(|_| truncated())?;
        let mut store = vec![0u8; hsize];
        r.read_exact(&mut store).map_err(|_| truncated())?;
        files = rpm_files(&index, &store);
    }
    let mut payload = super::decoder_for(r)?;
    cpio_with(&mut payload, Some(&files), data, visit)
}

/// The files an rpm's main header lists, in payload order: names from DIRNAMES / BASENAMES / DIRINDEXES, sizes, modes and
/// times. Empty when the header does not list them (an old package: its cpio then names its members itself).
fn rpm_files(index: &[u8], store: &[u8]) -> Vec<Member> {
    let be32 = |b: &[u8], i: usize| -> Option<u32> { b.get(i..i + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]])) };
    let mut tags: HashMap<u32, (u32, usize, usize)> = HashMap::new();
    for e in index.chunks_exact(16) {
        let (Some(tag), Some(ty), Some(off), Some(count)) = (be32(e, 0), be32(e, 4), be32(e, 8), be32(e, 12)) else { continue };
        tags.insert(tag, (ty, off as usize, count as usize));
    }
    let ints = |tag: u32| -> Vec<u64> {
        let Some(&(ty, off, count)) = tags.get(&tag) else { return Vec::new() };
        let width = match ty {
            3 => 2,
            4 => 4,
            5 => 8,
            _ => return Vec::new(),
        };
        (0..count.min(1 << 20))
            .map_while(|k| {
                let at = off.checked_add(k * width)?;
                let b = store.get(at..at + width)?;
                Some(b.iter().fold(0u64, |a, &x| a << 8 | x as u64))
            })
            .collect()
    };
    let strings = |tag: u32| -> Vec<String> {
        let Some(&(_, off, count)) = tags.get(&tag) else { return Vec::new() };
        let mut out = Vec::new();
        let mut at = off;
        for _ in 0..count.min(1 << 20) {
            let Some(rest) = store.get(at..) else { break };
            let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
            out.push(String::from_utf8_lossy(&rest[..end]).into_owned());
            at += end + 1;
        }
        out
    };
    let base = strings(1117);
    let dirs = strings(1118);
    let dir_of = ints(1116);
    let mut sizes = ints(5008);
    if sizes.is_empty() {
        sizes = ints(1028);
    }
    let modes = ints(1030);
    let times = ints(1034);
    base.iter()
        .enumerate()
        .map(|(i, b)| {
            let dir = dir_of.get(i).and_then(|&d| dirs.get(d as usize)).map(String::as_str).unwrap_or("");
            let name = format!("{dir}{b}").trim_start_matches('/').to_string();
            cpio_member(name, modes.get(i).copied().unwrap_or(0o100644) as u32, sizes.get(i).copied().unwrap_or(0), times.get(i).copied().unwrap_or(0))
        })
        .collect()
}

// ---------------------------------------------------------------- xar (.pkg, .xip)

/// A xar archive: macOS installer packages (`.pkg`, `.mpkg`), Xcode's `.xip`, Safari extensions. The table of contents is
/// zlib-compressed XML; each file's data sits in the heap after it, stored, gzip / zlib, bzip2, xz or lzma.
pub(crate) fn xar<R: Read + Seek>(mut f: R, data: bool, visit: &mut Visit) -> Result<()> {
    let mut h = [0u8; 28];
    f.read_exact(&mut h).map_err(|_| truncated())?;
    if &h[..4] != b"xar!" {
        bail!(crate::tr::tr("This file is not an archive, or its start is damaged."));
    }
    let hsize = u16::from_be_bytes([h[4], h[5]]) as u64;
    let toc_packed = u64::from_be_bytes(h[8..16].try_into().unwrap());
    let toc_size = u64::from_be_bytes(h[16..24].try_into().unwrap());
    if toc_size > 256 << 20 || toc_packed > 256 << 20 {
        return Err(damaged("xar table of contents"));
    }
    f.seek(SeekFrom::Start(hsize))?;
    let mut toc = String::with_capacity(toc_size as usize);
    flate2::read::ZlibDecoder::new((&mut f).take(toc_packed)).take(toc_size + 1).read_to_string(&mut toc).map_err(|_| damaged("xar table of contents"))?;
    let heap = hsize + toc_packed;
    let doc = roxmltree::Document::parse_with_options(&toc, roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: 4_000_000, ..Default::default() }).map_err(|_| damaged("xar table of contents"))?;
    let root = doc.descendants().find(|n| n.has_tag_name("toc")).ok_or_else(|| damaged("xar table of contents"))?;
    struct Item {
        name: String,
        kind: String,
        size: u64,
        length: u64,
        offset: u64,
        encoding: String,
        mtime: Option<SystemTime>,
    }
    let mut items = Vec::new();
    fn child_text<'a>(n: roxmltree::Node<'a, 'a>, tag: &str) -> Option<&'a str> {
        n.children().find(|c| c.has_tag_name(tag)).and_then(|c| c.text())
    }
    fn gather(n: roxmltree::Node, prefix: &str, out: &mut Vec<Item>, depth: usize) {
        if depth > 256 {
            return;
        }
        for file in n.children().filter(|c| c.has_tag_name("file")) {
            let name = child_text(file, "name").unwrap_or("").to_string();
            let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
            let kind = child_text(file, "type").unwrap_or("file").to_string();
            let d = file.children().find(|c| c.has_tag_name("data"));
            let num = |tag: &str| d.and_then(|d| child_text(d, tag)).and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
            let encoding = d
                .and_then(|d| d.children().find(|c| c.has_tag_name("encoding")))
                .and_then(|e| e.attribute("style"))
                .unwrap_or("application/octet-stream")
                .to_string();
            let mtime = child_text(file, "mtime").and_then(|s| chrono::DateTime::parse_from_rfc3339(s.trim()).ok()).map(SystemTime::from);
            out.push(Item { name: path.clone(), kind, size: num("size"), length: num("length"), offset: num("offset"), encoding, mtime });
            gather(file, &path, out, depth + 1);
        }
    }
    gather(root, "", &mut items, 0);
    for it in items {
        let is_dir = it.kind == "directory";
        let is_file = it.kind == "file";
        let m = Member { name: it.name, size: if is_file { it.size } else { 0 }, packed: it.length, is_dir, is_special: !is_dir && !is_file, mtime: it.mtime };
        if !data || !is_file {
            visit(&m, None)?;
            continue;
        }
        let start = heap.checked_add(it.offset).ok_or_else(|| damaged("xar offset"))?;
        f.seek(SeekFrom::Start(start))?;
        let raw = BufReader::new((&mut f).take(it.length));
        let mut body: Box<dyn Read + '_> = match it.encoding.as_str() {
            "application/octet-stream" | "" => Box::new(raw),
            "application/x-gzip" | "application/zlib" => Box::new(flate2::read::ZlibDecoder::new(raw)),
            "application/x-bzip2" => Box::new(bzip2::read::MultiBzDecoder::new(raw)),
            "application/x-xz" => Box::new(lzma_rust2::XzReader::new(raw, true)),
            "application/x-lzma" => Box::new(lzma_rust2::LzmaReader::new_mem_limit(raw, u32::MAX, None).map_err(|_| damaged("xar lzma"))?),
            other => bail!(crate::tr::tr("This archive uses a feature that is not supported yet: {feature}.").replace("{feature}", other)),
        };
        let mut limited = (&mut body).take(m.size);
        visit(&m, Some(&mut limited))?;
    }
    Ok(())
}

// ---------------------------------------------------------------- cab

/// A Windows cabinet (`.cab`: drivers, updates, installers), stored, MSZIP or LZX.
pub(crate) fn cab<R: Read + Seek>(f: R, data: bool, visit: &mut Visit) -> Result<()> {
    let mut c = cab::Cabinet::new(f).map_err(|e| anyhow::Error::new(e).context(crate::tr::tr("This file is not an archive, or its start is damaged.")))?;
    let mut list = Vec::new();
    for folder in c.folder_entries() {
        for file in folder.file_entries() {
            let mtime = file.datetime().and_then(|t| {
                let u = t.assume_utc().unix_timestamp();
                (u > 0).then(|| UNIX_EPOCH + Duration::from_secs(u as u64))
            });
            list.push(Member { name: file.name().replace('\\', "/"), size: file.uncompressed_size() as u64, packed: 0, is_dir: false, is_special: false, mtime });
        }
    }
    for m in list {
        if !data {
            visit(&m, None)?;
            continue;
        }
        let name = m.name.replace('/', "\\");
        let mut r = c.read_file(&name).map_err(|e| anyhow::Error::new(e).context(crate::tr::tr("Could not read an archive entry: {display}").replace("{display}", &m.name)))?;
        visit(&m, Some(&mut r))?;
    }
    Ok(())
}

// ---------------------------------------------------------------- lzh / lha

/// An LHA / LZH archive (old Japanese and Amiga software, game data): methods lh0 to lh7, lhx, lz4, lz5, pm0.
pub(crate) fn lzh(path: &Path, counter: Rc<Cell<u64>>, data: bool, visit: &mut Visit) -> Result<()> {
    // (delharc wants a reader it may send between threads: the file itself, its bytes counted in an atomic copied to the
    // progress between members)
    let read = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let f = std::fs::File::open(path).with_context(|| crate::tr::tr("Could not open the archive: {path}").replace("{path}", &path.display().to_string()))?;
    let mut r = delharc::LhaDecodeReader::new(BufReader::with_capacity(super::CHUNK, SendCounted { inner: f, n: read.clone() }))
        .map_err(|e| anyhow::Error::new(e).context(crate::tr::tr("This file is not an archive, or its start is damaged.")))?;
    loop {
        let h = r.header();
        let is_dir = h.is_directory();
        let name = h.parse_pathname().to_string_lossy().replace('\\', "/");
        let mtime = h.parse_last_modified().to_utc().and_then(|t| {
            let s = t.timestamp();
            (s > 0).then(|| UNIX_EPOCH + Duration::from_secs(s as u64))
        });
        let m = Member { name, size: h.original_size, packed: h.compressed_size, is_dir, is_special: false, mtime };
        counter.set(read.load(std::sync::atomic::Ordering::Relaxed));
        if data && !is_dir {
            if !r.is_decoder_supported() {
                bail!(crate::tr::tr("This archive uses a feature that is not supported yet: {feature}.").replace("{feature}", "LHA compression method"));
            }
            visit(&m, Some(&mut r))?;
            r.crc_check().map_err(|_| anyhow::anyhow!(crate::tr::tr("\"{name}\" came out damaged (the checksum does not match). The archive may be damaged; try downloading it again.").replace("{name}", &m.name)))?;
        } else {
            visit(&m, None)?;
        }
        if !r.next_file().map_err(|e| anyhow::Error::new(e).context(damaged("lzh header")))? {
            return Ok(());
        }
    }
}

// ---------------------------------------------------------------- .Z (Unix compress)

/// The stream of the old Unix `compress` (`.Z`, `.taz`, `.tar.Z`): LZW, 9 to 16-bit codes.
pub(crate) struct ZReader<R> {
    inner: R,
    max_bits: u32,
    block_mode: bool,
    bits: u32,
    /// Bit buffer (LSB first) and how many bits it holds.
    acc: u64,
    nacc: u32,
    /// Bits read since the current code width began: a width change skips to the end of the group of 8 codes.
    in_group: u64,
    prefix: Vec<u16>,
    suffix: Vec<u8>,
    next: u32,
    prev: Option<u16>,
    first: u8,
    out: Vec<u8>,
    pos: usize,
    stack: Vec<u8>,
    done: bool,
}

impl<R: Read> ZReader<R> {
    pub(crate) fn new(mut inner: R) -> io::Result<Self> {
        let mut h = [0u8; 3];
        inner.read_exact(&mut h)?;
        if h[..2] != [0x1f, 0x9d] {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "not a .Z stream"));
        }
        let max_bits = (h[2] & 0x1f) as u32;
        if !(9..=16).contains(&max_bits) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, ".Z code width"));
        }
        let block_mode = h[2] & 0x80 != 0;
        let mut prefix = vec![0u16; 1 << 16];
        let mut suffix = vec![0u8; 1 << 16];
        for i in 0..256 {
            suffix[i] = i as u8;
            prefix[i] = 0;
        }
        Ok(ZReader {
            inner,
            max_bits,
            block_mode,
            bits: 9,
            acc: 0,
            nacc: 0,
            in_group: 0,
            prefix,
            suffix,
            next: if block_mode { 257 } else { 256 },
            prev: None,
            first: 0,
            out: Vec::with_capacity(64 * 1024),
            pos: 0,
            stack: Vec::with_capacity(1 << 16),
            done: false,
        })
    }

    /// The next code, or `None` at the end of the stream.
    fn code(&mut self) -> io::Result<Option<u32>> {
        while self.nacc < self.bits {
            let mut b = [0u8; 1];
            if self.inner.read(&mut b)? == 0 {
                return Ok(None);
            }
            self.acc |= (b[0] as u64) << self.nacc;
            self.nacc += 8;
        }
        let c = (self.acc & ((1u64 << self.bits) - 1)) as u32;
        self.acc >>= self.bits;
        self.nacc -= self.bits;
        self.in_group += self.bits as u64;
        Ok(Some(c))
    }

    /// Skips the rest of the current group of 8 codes (`compress` writes codes `bits` bytes at a time and starts a new group when
    /// the width changes or the table is cleared).
    fn end_group(&mut self) -> io::Result<()> {
        let group = self.bits as u64 * 8;
        let rem = self.in_group % group;
        if rem != 0 {
            let mut skip = group - rem;
            let from_acc = (skip.min(self.nacc as u64)) as u32;
            self.acc >>= from_acc;
            self.nacc -= from_acc;
            skip -= from_acc as u64;
            while skip >= 8 {
                let mut b = [0u8; 1];
                if self.inner.read(&mut b)? == 0 {
                    break;
                }
                skip -= 8;
            }
        }
        self.in_group = 0;
        Ok(())
    }

    fn fill(&mut self) -> io::Result<()> {
        self.out.clear();
        self.pos = 0;
        while self.out.len() < 32 * 1024 {
            let Some(c) = self.code()? else {
                self.done = true;
                return Ok(());
            };
            if self.block_mode && c == 256 {
                self.end_group()?;
                self.bits = 9;
                // (compress wastes code 256 after a clear: the next entry is 257)
                self.next = 257;
                self.prev = None;
                continue;
            }
            let Some(prev) = self.prev else {
                if c > 255 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, ".Z data damaged"));
                }
                self.out.push(c as u8);
                self.prev = Some(c as u16);
                self.first = c as u8;
                continue;
            };
            self.stack.clear();
            let mut cur = c;
            if c >= self.next {
                if c > self.next {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, ".Z data damaged"));
                }
                self.stack.push(self.first);
                cur = prev as u32;
            }
            while cur > 255 {
                self.stack.push(self.suffix[cur as usize]);
                cur = self.prefix[cur as usize] as u32;
            }
            self.first = cur as u8;
            self.stack.push(self.first);
            self.out.extend(self.stack.iter().rev());
            if self.next < (1 << self.max_bits) {
                self.prefix[self.next as usize] = prev;
                self.suffix[self.next as usize] = self.first;
                self.next += 1;
            }
            self.prev = Some(c as u16);
            if self.next >= (1 << self.bits) && self.bits < self.max_bits {
                self.end_group()?;
                self.bits += 1;
            }
        }
        Ok(())
    }
}

impl<R: Read> Read for ZReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.out.len() {
            if self.done {
                return Ok(0);
            }
            self.fill()?;
            if self.out.is_empty() {
                return Ok(0);
            }
        }
        let n = buf.len().min(self.out.len() - self.pos);
        buf[..n].copy_from_slice(&self.out[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}
