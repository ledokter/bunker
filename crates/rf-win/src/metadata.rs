//! A picture's metadata: taking it away (EXIF, GPS, XMP, IPTC, comments, the embedded thumbnail) and changing its dates.
//!
//! WHY NO LIBRARY: JPEG segments, PNG chunks and WebP's RIFF chunks are simple to take apart and put back, and the dates inside
//! EXIF have a fixed length ("YYYY:MM:DD HH:MM:SS"), so they are written in place without rebuilding the EXIF block. Nothing else
//! of the file is touched: the picture's bytes, its colour profile (JPEG APP2 ICC, PNG iCCP/sRGB/gAMA/cHRM, WebP ICCP) and the
//! Adobe marker JPEG colours depend on stay as they are.
//!
//! WHAT IS KEPT WHEN STRIPPING: the orientation. A phone photo stored sideways is turned upright by its EXIF Orientation; taking
//! it away shows the picture on its side, so a minimal EXIF holding only that tag takes the old one's place.
//!
//! SAFE WRITES: the new file is written next to the old one (`.<name>.oxy-tmp`) and then replaces it in one move; its dates
//! (created, modified, accessed) are put back as they were, unless the user changed them. An error leaves the original as it was.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Jpeg,
    Png,
    Webp,
}

fn kind_of(path: &Path) -> Option<Kind> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "jpe" | "jfif" => Some(Kind::Jpeg),
        "png" => Some(Kind::Png),
        "webp" => Some(Kind::Webp),
        _ => None,
    }
}

/// Whether the metadata inside this file can be taken away and its dates changed (JPEG, PNG, WebP). Other files: only the file's
/// own dates.
pub fn supported(path: &Path) -> bool {
    kind_of(path).is_some()
}

// ---- the containers -------------------------------------------------------------------------------------------------------

const XMP_JPEG: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const XMP_JPEG_EXT: &[u8] = b"http://ns.adobe.com/xmp/extension/\0";
const XMP_PNG_KEY: &[u8] = b"XML:com.adobe.xmp";

/// A picture taken apart: its parts in order, each with its name (a JPEG marker, a PNG or WebP chunk type) and its content.
#[derive(Clone, Debug)]
enum Container {
    /// The segments before the scan, then everything from the start of the scan (SOS) to the end, kept as it is.
    Jpeg { segs: Vec<(u8, Vec<u8>)>, tail: Vec<u8> },
    Png(Vec<([u8; 4], Vec<u8>)>),
    Webp(Vec<([u8; 4], Vec<u8>)>),
}

fn be16(b: &[u8]) -> usize {
    u16::from_be_bytes([b[0], b[1]]) as usize
}

impl Container {
    fn parse(kind: Kind, b: &[u8]) -> anyhow::Result<Container> {
        let bad = || anyhow::anyhow!("not a well-formed {kind:?} file");
        match kind {
            Kind::Jpeg => {
                anyhow::ensure!(b.starts_with(&[0xFF, 0xD8]), bad());
                let (mut segs, mut i) = (Vec::new(), 2usize);
                loop {
                    // fill bytes (0xFF repeated) may come before a marker
                    while b.get(i) == Some(&0xFF) && b.get(i + 1) == Some(&0xFF) {
                        i += 1;
                    }
                    anyhow::ensure!(b.get(i) == Some(&0xFF) && i + 1 < b.len(), bad());
                    let m = b[i + 1];
                    // the scan (or a file with no scan): the rest goes back as it is
                    if m == 0xDA || m == 0xD9 {
                        return Ok(Container::Jpeg { segs, tail: b[i..].to_vec() });
                    }
                    anyhow::ensure!(i + 4 <= b.len(), bad());
                    let len = be16(&b[i + 2..]);
                    anyhow::ensure!(len >= 2 && i + 2 + len <= b.len(), bad());
                    segs.push((m, b[i + 4..i + 2 + len].to_vec()));
                    i += 2 + len;
                }
            }
            Kind::Png => {
                anyhow::ensure!(b.starts_with(b"\x89PNG\r\n\x1a\n"), bad());
                let (mut chunks, mut i) = (Vec::new(), 8usize);
                while i + 12 <= b.len() {
                    let len = u32::from_be_bytes(b[i..i + 4].try_into()?) as usize;
                    anyhow::ensure!(i + 12 + len <= b.len(), bad());
                    let kind: [u8; 4] = b[i + 4..i + 8].try_into()?;
                    chunks.push((kind, b[i + 8..i + 8 + len].to_vec()));
                    i += 12 + len;
                    if &kind == b"IEND" {
                        break;
                    }
                }
                anyhow::ensure!(chunks.last().is_some_and(|c| &c.0 == b"IEND"), bad());
                Ok(Container::Png(chunks))
            }
            Kind::Webp => {
                anyhow::ensure!(b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP", bad());
                let end = (u32::from_le_bytes(b[4..8].try_into()?) as usize + 8).min(b.len());
                let (mut chunks, mut i) = (Vec::new(), 12usize);
                while i + 8 <= end {
                    let id: [u8; 4] = b[i..i + 4].try_into()?;
                    let len = u32::from_le_bytes(b[i + 4..i + 8].try_into()?) as usize;
                    anyhow::ensure!(i + 8 + len <= end, bad());
                    chunks.push((id, b[i + 8..i + 8 + len].to_vec()));
                    // chunks are padded to an even length
                    i += 8 + len + (len & 1);
                }
                Ok(Container::Webp(chunks))
            }
        }
    }

    fn to_bytes(&self) -> anyhow::Result<Vec<u8>> {
        let mut out = Vec::new();
        match self {
            Container::Jpeg { segs, tail } => {
                out.extend_from_slice(&[0xFF, 0xD8]);
                for (m, data) in segs {
                    anyhow::ensure!(data.len() + 2 <= 0xFFFF, "a JPEG segment longer than 64 KB");
                    out.extend_from_slice(&[0xFF, *m]);
                    out.extend_from_slice(&((data.len() + 2) as u16).to_be_bytes());
                    out.extend_from_slice(data);
                }
                out.extend_from_slice(tail);
            }
            Container::Png(chunks) => {
                out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
                for (kind, data) in chunks {
                    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
                    out.extend_from_slice(kind);
                    out.extend_from_slice(data);
                    let mut h = crc32fast::Hasher::new();
                    h.update(kind);
                    h.update(data);
                    out.extend_from_slice(&h.finalize().to_be_bytes());
                }
            }
            Container::Webp(chunks) => {
                out.extend_from_slice(b"RIFF\0\0\0\0WEBP");
                for (id, data) in chunks {
                    out.extend_from_slice(id);
                    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
                    out.extend_from_slice(data);
                    if data.len() & 1 == 1 {
                        out.push(0);
                    }
                }
                let size = (out.len() - 8) as u32;
                out[4..8].copy_from_slice(&size.to_le_bytes());
            }
        }
        Ok(out)
    }

    /// The EXIF block (a TIFF structure, without JPEG's "Exif\0\0"), and where it is.
    fn exif(&self) -> Option<(usize, &[u8])> {
        match self {
            Container::Jpeg { segs, .. } => segs.iter().enumerate().find(|(_, (m, d))| *m == 0xE1 && d.starts_with(b"Exif\0\0")).map(|(i, (_, d))| (i, &d[6..])),
            Container::Png(c) => c.iter().enumerate().find(|(_, (k, _))| k == b"eXIf").map(|(i, (_, d))| (i, d.as_slice())),
            Container::Webp(c) => c.iter().enumerate().find(|(_, (k, _))| k == b"EXIF").map(|(i, (_, d))| (i, d.strip_prefix(b"Exif\0\0").unwrap_or(d))),
        }
    }

    /// Puts `tiff` in place of the EXIF block at `at` (as `exif` found it).
    fn set_exif(&mut self, at: usize, tiff: Vec<u8>) {
        match self {
            Container::Jpeg { segs, .. } => segs[at].1 = [b"Exif\0\0".as_slice(), &tiff].concat(),
            Container::Png(c) => c[at].1 = tiff,
            Container::Webp(c) => {
                let prefixed = c[at].1.starts_with(b"Exif\0\0");
                c[at].1 = if prefixed { [b"Exif\0\0".as_slice(), &tiff].concat() } else { tiff };
            }
        }
    }

    /// The XMP packet (text), and where it is.
    fn xmp(&self) -> Option<(usize, String)> {
        match self {
            Container::Jpeg { segs, .. } => segs
                .iter()
                .enumerate()
                .find(|(_, (m, d))| *m == 0xE1 && d.starts_with(XMP_JPEG))
                .map(|(i, (_, d))| (i, String::from_utf8_lossy(&d[XMP_JPEG.len()..]).into_owned())),
            Container::Png(c) => c.iter().enumerate().find_map(|(i, (k, d))| (k == b"iTXt").then(|| png_xmp_text(d)).flatten().map(|t| (i, t))),
            Container::Webp(c) => c.iter().enumerate().find(|(_, (k, _))| k == b"XMP ").map(|(i, (_, d))| (i, String::from_utf8_lossy(d).into_owned())),
        }
    }

    fn set_xmp(&mut self, at: usize, text: &str) {
        match self {
            Container::Jpeg { segs, .. } => segs[at].1 = [XMP_JPEG, text.as_bytes()].concat(),
            // keyword, not compressed, no language, no translated keyword
            Container::Png(c) => c[at].1 = [XMP_PNG_KEY, b"\0\0\0\0\0", text.as_bytes()].concat(),
            Container::Webp(c) => c[at].1 = text.as_bytes().to_vec(),
        }
    }
}

/// The text of a PNG iTXt chunk when it is the XMP packet, not compressed (the way every writer stores it).
fn png_xmp_text(d: &[u8]) -> Option<String> {
    let rest = d.strip_prefix(XMP_PNG_KEY)?.strip_prefix(b"\0")?;
    let (&compressed, rest) = rest.split_first()?;
    if compressed != 0 {
        return None;
    }
    let rest = &rest[1..];
    let lang_end = rest.iter().position(|&b| b == 0)?;
    let rest = &rest[lang_end + 1..];
    let key_end = rest.iter().position(|&b| b == 0)?;
    Some(String::from_utf8_lossy(&rest[key_end + 1..]).into_owned())
}

// ---- EXIF, read as a TIFF structure -----------------------------------------------------------------------------------------

/// Where one tag's value lies in the TIFF block.
#[derive(Clone, Copy, Debug)]
struct Entry {
    tag: u16,
    /// 0 = IFD0, 1 = the Exif IFD, 2 = the GPS IFD.
    ifd: u8,
    typ: u16,
    count: usize,
    at: usize,
}

const IFD0: u8 = 0;
const EXIF_IFD: u8 = 1;
const GPS_IFD: u8 = 2;

fn le(tiff: &[u8]) -> bool {
    tiff.starts_with(b"II")
}

fn rd16(t: &[u8], at: usize) -> Option<u16> {
    let b: [u8; 2] = t.get(at..at + 2)?.try_into().ok()?;
    Some(if le(t) { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })
}

fn rd32(t: &[u8], at: usize) -> Option<u32> {
    let b: [u8; 4] = t.get(at..at + 4)?.try_into().ok()?;
    Some(if le(t) { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) })
}

fn wr32(t: &mut [u8], at: usize, v: u32) {
    let b = if le(t) { v.to_le_bytes() } else { v.to_be_bytes() };
    t[at..at + 4].copy_from_slice(&b);
}

/// Every entry of IFD0, the Exif IFD and the GPS IFD, with where its value lies. A damaged structure gives what could be read.
fn entries(tiff: &[u8]) -> Vec<Entry> {
    let mut out = Vec::new();
    if !(tiff.starts_with(b"II*\0") || tiff.starts_with(b"MM\0*")) {
        return out;
    }
    let mut todo = vec![(IFD0, rd32(tiff, 4).unwrap_or(0) as usize)];
    let mut seen = 0;
    while let Some((ifd, pos)) = todo.pop() {
        seen += 1;
        let Some(n) = rd16(tiff, pos) else { continue };
        if seen > 4 || n > 512 {
            break;
        }
        for k in 0..n as usize {
            let e = pos + 2 + k * 12;
            let (Some(tag), Some(typ), Some(count)) = (rd16(tiff, e), rd16(tiff, e + 2), rd32(tiff, e + 4)) else { break };
            let size = match typ {
                1 | 2 | 6 | 7 => 1,
                3 | 8 => 2,
                4 | 9 | 11 => 4,
                5 | 10 | 12 => 8,
                _ => continue,
            } * count as usize;
            let at = if size <= 4 { e + 8 } else { rd32(tiff, e + 8).unwrap_or(u32::MAX) as usize };
            if at.saturating_add(size) > tiff.len() {
                continue;
            }
            out.push(Entry { tag, ifd, typ, count: count as usize, at });
            if ifd == IFD0 && (tag == 0x8769 || tag == 0x8825) {
                if let Some(p) = rd32(tiff, e + 8) {
                    todo.push((if tag == 0x8769 { EXIF_IFD } else { GPS_IFD }, p as usize));
                }
            }
        }
    }
    out
}

fn find(es: &[Entry], ifd: u8, tag: u16) -> Option<Entry> {
    es.iter().copied().find(|e| e.ifd == ifd && e.tag == tag)
}

fn ascii(tiff: &[u8], e: Entry) -> String {
    let b = &tiff[e.at..e.at + e.count];
    String::from_utf8_lossy(b.split(|&c| c == 0).next().unwrap_or(b)).trim().to_string()
}

/// The EXIF Orientation (1 to 8), 1 when there is none.
fn orientation(tiff: &[u8]) -> u16 {
    find(&entries(tiff), IFD0, 0x0112).filter(|e| e.typ == 3).and_then(|e| rd16(tiff, e.at)).filter(|o| (1..=8).contains(o)).unwrap_or(1)
}

/// A TIFF block holding the Orientation tag only (little-endian: header, one IFD with one entry, no next IFD).
fn minimal_orientation_exif(orientation: u16) -> Vec<u8> {
    let mut t = b"II*\0".to_vec();
    t.extend_from_slice(&8u32.to_le_bytes());
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&0x0112u16.to_le_bytes());
    t.extend_from_slice(&3u16.to_le_bytes());
    t.extend_from_slice(&1u32.to_le_bytes());
    t.extend_from_slice(&orientation.to_le_bytes());
    t.extend_from_slice(&[0, 0]);
    t.extend_from_slice(&0u32.to_le_bytes());
    t
}

// ---- stripping ----------------------------------------------------------------------------------------------------------------

/// What [`strip`] took away, in words the user knows ("EXIF", "GPS", "XMP", "IPTC", "Comment", "Thumbnail"); empty when the
/// file had none of it (and then the file was not rewritten).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripReport {
    pub removed: Vec<&'static str>,
}

/// Takes away EXIF (GPS and the embedded thumbnail with it), XMP, IPTC and the comments; keeps the orientation and the colour
/// profile. Blocking (a whole file read and written): a background thread.
pub fn strip(path: &Path) -> anyhow::Result<StripReport> {
    let kind = kind_of(path).ok_or_else(|| anyhow::anyhow!("{}", crate::tr::tr("This file type is not supported.")))?;
    let bytes = std::fs::read(path)?;
    let mut c = Container::parse(kind, &bytes)?;
    let mut report = StripReport::default();
    let mut note = |what: &'static str| {
        if !report.removed.contains(&what) {
            report.removed.push(what);
        }
    };
    let keep_orientation = c.exif().map(|(_, t)| {
        let es = entries(t);
        // IFD1 (the thumbnail) follows IFD0: a next-IFD offset that is not zero
        let n0 = rd32(t, 4).and_then(|p| rd16(t, p as usize).map(|n| (p as usize, n as usize)));
        let thumbnail = n0.and_then(|(p, n)| rd32(t, p + 2 + n * 12)).is_some_and(|next| next != 0);
        // an EXIF holding the orientation alone is what a strip leaves: nothing more to take away
        if thumbnail || es.iter().any(|e| e.tag != 0x0112) {
            note("EXIF");
        }
        if es.iter().any(|e| e.ifd == GPS_IFD) {
            note("GPS");
        }
        if thumbnail {
            note("Thumbnail");
        }
        orientation(t)
    });
    match &mut c {
        Container::Jpeg { segs, .. } => {
            for (m, d) in segs.iter() {
                match m {
                    0xE1 if d.starts_with(XMP_JPEG) || d.starts_with(XMP_JPEG_EXT) => note("XMP"),
                    0xED => note("IPTC"),
                    0xFE => note("Comment"),
                    _ => {}
                }
            }
            let exif_at = segs.iter().position(|(m, d)| *m == 0xE1 && d.starts_with(b"Exif\0\0"));
            let mut i = 0;
            segs.retain(|(m, d)| {
                let here = i;
                i += 1;
                let exif = *m == 0xE1 && d.starts_with(b"Exif\0\0");
                // the orientation stays: the EXIF segment is kept and replaced below
                (exif && Some(here) == exif_at && keep_orientation.is_some_and(|o| o != 1))
                    || !(exif || (*m == 0xE1 && (d.starts_with(XMP_JPEG) || d.starts_with(XMP_JPEG_EXT))) || *m == 0xED || *m == 0xFE)
            });
        }
        Container::Png(chunks) => {
            for (k, d) in chunks.iter() {
                match k {
                    b"iTXt" if d.starts_with(XMP_PNG_KEY) => note("XMP"),
                    b"tEXt" | b"zTXt" | b"iTXt" | b"tIME" => note("Comment"),
                    _ => {}
                }
            }
            let keep = keep_orientation.is_some_and(|o| o != 1);
            chunks.retain(|(k, _)| !matches!(k, b"tEXt" | b"zTXt" | b"iTXt" | b"tIME") && (k != b"eXIf" || keep));
        }
        Container::Webp(chunks) => {
            if chunks.iter().any(|(k, _)| k == b"XMP ") {
                note("XMP");
            }
            let keep = keep_orientation.is_some_and(|o| o != 1);
            chunks.retain(|(k, _)| k != b"XMP " && (k != b"EXIF" || keep));
            // VP8X says which chunks are there: an XMP or EXIF flag left on for a chunk that is gone confuses some readers
            if let Some((_, d)) = chunks.iter_mut().find(|(k, _)| k == b"VP8X") {
                if let Some(flags) = d.first_mut() {
                    *flags &= !0x04;
                    if !keep {
                        *flags &= !0x08;
                    }
                }
            }
        }
    }
    if let Some(o) = keep_orientation.filter(|o| *o != 1) {
        if let Some((at, _)) = c.exif() {
            c.set_exif(at, minimal_orientation_exif(o));
        }
    }
    if report.removed.is_empty() {
        return Ok(report);
    }
    replace_safely(path, &c.to_bytes()?, None)?;
    Ok(report)
}

// ---- dates -------------------------------------------------------------------------------------------------------------------

/// The dates a picture or any file can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DateKey {
    ExifOriginal,
    ExifDigitized,
    ExifModified,
    /// GPS time, always UTC.
    GpsDate,
    XmpCreate,
    XmpModify,
    XmpMetadata,
    PhotoshopCreated,
    FileCreated,
    FileModified,
    FileAccessed,
}

impl DateKey {
    pub fn is_file_date(self) -> bool {
        matches!(self, DateKey::FileCreated | DateKey::FileModified | DateKey::FileAccessed)
    }
}

/// One date found: local time as written (GPS: UTC), and the time zone the file states beside it, if any ("+02:00").
#[derive(Clone, Debug, PartialEq)]
pub struct DateField {
    pub key: DateKey,
    pub value: NaiveDateTime,
    pub offset: Option<String>,
}

const EXIF_DATES: [(DateKey, u8, u16, u16); 3] =
    [(DateKey::ExifOriginal, EXIF_IFD, 0x9003, 0x9011), (DateKey::ExifDigitized, EXIF_IFD, 0x9004, 0x9012), (DateKey::ExifModified, IFD0, 0x0132, 0x9010)];
const XMP_DATES: [(DateKey, &str); 4] =
    [(DateKey::XmpCreate, "xmp:CreateDate"), (DateKey::XmpModify, "xmp:ModifyDate"), (DateKey::XmpMetadata, "xmp:MetadataDate"), (DateKey::PhotoshopCreated, "photoshop:DateCreated")];

fn parse_exif_date(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s.get(..19)?, "%Y:%m:%d %H:%M:%S").ok()
}

/// An XMP date: "2024-05-03T10:11:12.345+02:00", or shorter (no seconds, no time). Gives the time and what followed it (the zone).
fn parse_xmp_date(s: &str) -> Option<(NaiveDateTime, Option<String>)> {
    let zone_at = s.find(['Z', '+']).or_else(|| s.get(10..).and_then(|t| t.find('-')).map(|i| i + 10)).unwrap_or(s.len());
    let (when, zone) = s.split_at(zone_at);
    let when = when.split('.').next().unwrap_or(when);
    let t = ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"].iter().find_map(|f| NaiveDateTime::parse_from_str(when, f).ok()).or_else(|| {
        NaiveDate::parse_from_str(when, "%Y-%m-%d").ok().map(|d| d.and_time(NaiveTime::MIN))
    })?;
    Some((t, (!zone.is_empty()).then(|| zone.to_string())))
}

/// Where an XMP property's value is in the packet: `name="value"` or `<name>value</name>`.
fn xmp_value_range(xmp: &str, name: &str) -> Option<std::ops::Range<usize>> {
    for open in [format!("{name}=\""), format!("{name}='")] {
        if let Some(i) = xmp.find(&open) {
            let start = i + open.len();
            let close = open.chars().last()?;
            return Some(start..start + xmp[start..].find(close)?);
        }
    }
    let open = format!("<{name}>");
    let start = xmp.find(&open)? + open.len();
    Some(start..start + xmp[start..].find('<')?)
}

fn local(t: std::io::Result<std::time::SystemTime>) -> Option<NaiveDateTime> {
    t.ok().map(|t| DateTime::<Local>::from(t).naive_local())
}

/// Every date of the file: its metadata's (those present) and the file's own three (always).
pub fn read_dates(path: &Path) -> anyhow::Result<Vec<DateField>> {
    let mut out = Vec::new();
    if let Some(kind) = kind_of(path) {
        let bytes = std::fs::read(path)?;
        if let Ok(c) = Container::parse(kind, &bytes) {
            if let Some((_, t)) = c.exif() {
                let es = entries(t);
                for (key, ifd, tag, zone_tag) in EXIF_DATES {
                    if let Some(value) = find(&es, ifd, tag).filter(|e| e.typ == 2).and_then(|e| parse_exif_date(&ascii(t, e))) {
                        let offset = find(&es, EXIF_IFD, zone_tag).filter(|e| e.typ == 2).map(|e| ascii(t, e)).filter(|z| !z.is_empty());
                        out.push(DateField { key, value, offset });
                    }
                }
                let date = find(&es, GPS_IFD, 0x001D).filter(|e| e.typ == 2).and_then(|e| NaiveDate::parse_from_str(&ascii(t, e), "%Y:%m:%d").ok());
                if let Some(date) = date {
                    let time = find(&es, GPS_IFD, 0x0007).filter(|e| e.typ == 5 && e.count == 3).and_then(|e| {
                        let part = |k: usize| Some(rd32(t, e.at + k * 8)? as f64 / rd32(t, e.at + k * 8 + 4)?.max(1) as f64);
                        NaiveTime::from_hms_opt(part(0)? as u32, part(1)? as u32, part(2)? as u32)
                    });
                    out.push(DateField { key: DateKey::GpsDate, value: date.and_time(time.unwrap_or(NaiveTime::MIN)), offset: Some("UTC".into()) });
                }
            }
            if let Some((_, xmp)) = c.xmp() {
                for (key, name) in XMP_DATES {
                    if let Some((value, offset)) = xmp_value_range(&xmp, name).and_then(|r| parse_xmp_date(&xmp[r])) {
                        out.push(DateField { key, value, offset });
                    }
                }
            }
        }
    }
    let m = std::fs::metadata(path)?;
    for (key, t) in [(DateKey::FileCreated, local(m.created())), (DateKey::FileModified, local(m.modified())), (DateKey::FileAccessed, local(m.accessed()))] {
        if let Some(value) = t {
            out.push(DateField { key, value, offset: None });
        }
    }
    Ok(out)
}

/// Every date present moved by `by` (an hour lost to the camera's clock, a trip in another time zone).
pub fn shift_all(fields: &[DateField], by: chrono::Duration) -> Vec<(DateKey, NaiveDateTime)> {
    fields.iter().filter_map(|f| f.value.checked_add_signed(by).map(|v| (f.key, v))).collect()
}

/// Writes the dates asked for (only those): inside the metadata first, with a safe replacement of the file, then the file's own
/// dates, last, so the replacement does not change them again. Dates the file does not carry are not added.
pub fn write_dates(path: &Path, changes: &[(DateKey, NaiveDateTime)]) -> anyhow::Result<()> {
    let inner: Vec<_> = changes.iter().filter(|(k, _)| !k.is_file_date()).copied().collect();
    let file_times = FileTimes3 {
        created: changes.iter().find(|(k, _)| *k == DateKey::FileCreated).map(|c| c.1),
        modified: changes.iter().find(|(k, _)| *k == DateKey::FileModified).map(|c| c.1),
        accessed: changes.iter().find(|(k, _)| *k == DateKey::FileAccessed).map(|c| c.1),
    };
    if !inner.is_empty() {
        let kind = kind_of(path).ok_or_else(|| anyhow::anyhow!("{}", crate::tr::tr("This file type is not supported.")))?;
        let bytes = std::fs::read(path)?;
        let mut c = Container::parse(kind, &bytes)?;
        if let Some((at, t)) = c.exif() {
            let mut t = t.to_vec();
            let es = entries(&t);
            for (key, when) in &inner {
                if let Some((_, ifd, tag, _)) = EXIF_DATES.iter().find(|d| d.0 == *key) {
                    if let Some(e) = find(&es, *ifd, *tag).filter(|e| e.typ == 2 && e.count >= 19) {
                        t[e.at..e.at + 19].copy_from_slice(when.format("%Y:%m:%d %H:%M:%S").to_string().as_bytes());
                    }
                }
                if *key == DateKey::GpsDate {
                    if let Some(e) = find(&es, GPS_IFD, 0x001D).filter(|e| e.typ == 2 && e.count >= 10) {
                        t[e.at..e.at + 10].copy_from_slice(when.format("%Y:%m:%d").to_string().as_bytes());
                    }
                    if let Some(e) = find(&es, GPS_IFD, 0x0007).filter(|e| e.typ == 5 && e.count == 3) {
                        use chrono::Timelike;
                        for (k, v) in [when.hour(), when.minute(), when.second()].into_iter().enumerate() {
                            wr32(&mut t, e.at + k * 8, v);
                            wr32(&mut t, e.at + k * 8 + 4, 1);
                        }
                    }
                }
            }
            c.set_exif(at, t);
        }
        if let Some((at, mut xmp)) = c.xmp() {
            for (key, when) in &inner {
                if let Some((_, name)) = XMP_DATES.iter().find(|d| d.0 == *key) {
                    if let Some(r) = xmp_value_range(&xmp, name) {
                        // the zone the packet stated stays
                        let zone = parse_xmp_date(&xmp[r.clone()]).and_then(|(_, z)| z).unwrap_or_default();
                        xmp.replace_range(r, &format!("{}{zone}", when.format("%Y-%m-%dT%H:%M:%S")));
                    }
                }
            }
            c.set_xmp(at, &xmp);
        }
        replace_safely(path, &c.to_bytes()?, Some(&file_times))?;
    } else if file_times.any() {
        set_times(path, &file_times, None)?;
    }
    Ok(())
}

// ---- writing ------------------------------------------------------------------------------------------------------------------

/// File dates to set; `None` keeps the one the file had.
#[derive(Default)]
struct FileTimes3 {
    created: Option<NaiveDateTime>,
    modified: Option<NaiveDateTime>,
    accessed: Option<NaiveDateTime>,
}

impl FileTimes3 {
    fn any(&self) -> bool {
        self.created.is_some() || self.modified.is_some() || self.accessed.is_some()
    }
}

fn to_system(t: NaiveDateTime) -> Option<std::time::SystemTime> {
    t.and_local_timezone(Local).earliest().map(std::time::SystemTime::from)
}

/// The file's dates: the ones asked for, the others as `before` had them (the replaced file's), or as they are.
fn set_times(path: &Path, want: &FileTimes3, before: Option<&std::fs::Metadata>) -> anyhow::Result<()> {
    use std::os::windows::fs::FileTimesExt;
    let f = std::fs::OpenOptions::new().write(true).open(path)?;
    let mut times = std::fs::FileTimes::new();
    let pick = |asked: Option<NaiveDateTime>, old: Option<std::time::SystemTime>| asked.and_then(to_system).or(old);
    if let Some(t) = pick(want.created, before.and_then(|m| m.created().ok())) {
        times = times.set_created(t);
    }
    if let Some(t) = pick(want.modified, before.and_then(|m| m.modified().ok())) {
        times = times.set_modified(t);
    }
    if let Some(t) = pick(want.accessed, before.and_then(|m| m.accessed().ok())) {
        times = times.set_accessed(t);
    }
    f.set_times(times)?;
    Ok(())
}

fn temp_beside(path: &Path) -> PathBuf {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    path.with_file_name(format!(".{name}.oxy-tmp"))
}

/// Writes `bytes` in place of `path` in one move, the file's dates kept (or set as `times` asks). The original stays whole on any
/// error, and the temporary file is removed.
fn replace_safely(path: &Path, bytes: &[u8], times: Option<&FileTimes3>) -> anyhow::Result<()> {
    let before = std::fs::metadata(path)?;
    anyhow::ensure!(!before.permissions().readonly(), "{}", crate::tr::tr("The file is read-only."));
    let tmp = temp_beside(path);
    let written = (|| -> anyhow::Result<()> {
        std::fs::write(&tmp, bytes)?;
        // (std's rename is MoveFileExW with MOVEFILE_REPLACE_EXISTING: one move, never half a file)
        std::fs::rename(&tmp, path)?;
        Ok(())
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    set_times(path, times.unwrap_or(&FileTimes3::default()), Some(&before))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A little-endian TIFF block: IFD0 (Orientation, DateTime, the Exif and GPS pointers), the Exif IFD (DateTimeOriginal,
    /// OffsetTimeOriginal), the GPS IFD (latitude ref, date, time), and a next-IFD offset that says a thumbnail follows.
    fn tiff(orientation: u16) -> Vec<u8> {
        fn entry(t: &mut Vec<u8>, tag: u16, typ: u16, count: u32, value: u32) {
            t.extend_from_slice(&tag.to_le_bytes());
            t.extend_from_slice(&typ.to_le_bytes());
            t.extend_from_slice(&count.to_le_bytes());
            t.extend_from_slice(&value.to_le_bytes());
        }
        // layout: header 8, IFD0 at 8 (4 entries: 2 + 48 + 4 = 54) → 62, Exif IFD at 62 (2 entries: 30) → 92, GPS IFD at 92
        // (3 entries: 42) → 134, data: DateTime 134 (20), DateTimeOriginal 154 (20), OffsetTime 174 (7) + pad, GPS date 182
        // (11) + pad, GPS time 194 (24) → 218
        let mut t = b"II*\0".to_vec();
        t.extend_from_slice(&8u32.to_le_bytes());
        t.extend_from_slice(&4u16.to_le_bytes());
        entry(&mut t, 0x0112, 3, 1, orientation as u32);
        entry(&mut t, 0x0132, 2, 20, 134);
        entry(&mut t, 0x8769, 4, 1, 62);
        entry(&mut t, 0x8825, 4, 1, 92);
        t.extend_from_slice(&218u32.to_le_bytes()); // "IFD1": a thumbnail
        t.extend_from_slice(&2u16.to_le_bytes());
        entry(&mut t, 0x9003, 2, 20, 154);
        entry(&mut t, 0x9011, 2, 7, 174);
        t.extend_from_slice(&0u32.to_le_bytes());
        t.extend_from_slice(&3u16.to_le_bytes());
        entry(&mut t, 0x0001, 2, 2, u32::from_le_bytes(*b"N\0\0\0"));
        entry(&mut t, 0x001D, 2, 11, 182);
        entry(&mut t, 0x0007, 5, 3, 194);
        t.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(t.len(), 134);
        t.extend_from_slice(b"2020:01:02 03:04:05\0");
        t.extend_from_slice(b"2020:01:02 03:04:05\0");
        t.extend_from_slice(b"+02:00\0\0");
        t.extend_from_slice(b"2020:01:02\0\0");
        for v in [1u32, 1, 4, 1, 5, 1] {
            t.extend_from_slice(&v.to_le_bytes());
        }
        assert_eq!(t.len(), 218);
        t.extend_from_slice(&0u16.to_le_bytes()); // the empty IFD1
        t
    }

    fn jpeg_with_everything(dir: &Path) -> PathBuf {
        let img = image::RgbImage::from_pixel(8, 8, image::Rgb([200, 30, 30]));
        let mut plain = std::io::Cursor::new(Vec::new());
        img.write_to(&mut plain, image::ImageFormat::Jpeg).unwrap();
        let Container::Jpeg { mut segs, tail } = Container::parse(Kind::Jpeg, plain.get_ref()).unwrap() else { unreachable!() };
        let xmp = r#"<x:xmpmeta><rdf:Description xmp:CreateDate="2020-01-02T03:04:05+02:00"><xmp:ModifyDate>2021-06-07T08:09:10</xmp:ModifyDate></rdf:Description></x:xmpmeta>"#;
        segs.insert(0, (0xE1, [b"Exif\0\0".as_slice(), &tiff(6)].concat()));
        segs.insert(1, (0xE1, [XMP_JPEG, xmp.as_bytes()].concat()));
        segs.insert(2, (0xE2, b"ICC_PROFILE\0\x01\x01fake profile".to_vec()));
        segs.insert(3, (0xED, b"Photoshop 3.0\0iptc".to_vec()));
        segs.insert(4, (0xFE, b"a comment".to_vec()));
        let p = dir.join("photo.jpg");
        std::fs::write(&p, Container::Jpeg { segs, tail }.to_bytes().unwrap()).unwrap();
        p
    }

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rf-metadata-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_minimal_exif_holds_the_orientation() {
        let ex = exif::Reader::new().read_raw(minimal_orientation_exif(6)).unwrap();
        let o = ex.get_field(exif::Tag::Orientation, exif::In::PRIMARY).and_then(|f| f.value.get_uint(0));
        assert_eq!(o, Some(6));
        assert_eq!(orientation(&minimal_orientation_exif(3)), 3);
    }

    #[test]
    fn stripping_a_jpeg_keeps_the_orientation_and_the_colour_profile() {
        let d = temp_dir("strip-jpeg");
        let p = jpeg_with_everything(&d);
        let report = strip(&p).unwrap();
        assert_eq!(report.removed, ["EXIF", "GPS", "Thumbnail", "XMP", "IPTC", "Comment"]);
        let bytes = std::fs::read(&p).unwrap();
        let c = Container::parse(Kind::Jpeg, &bytes).unwrap();
        let (_, t) = c.exif().expect("the orientation's EXIF");
        assert_eq!(orientation(t), 6);
        assert!(entries(t).iter().all(|e| e.tag == 0x0112), "nothing but the orientation");
        assert!(c.xmp().is_none());
        let Container::Jpeg { segs, .. } = &c else { unreachable!() };
        assert!(segs.iter().any(|(m, d)| *m == 0xE2 && d.starts_with(b"ICC_PROFILE")), "the colour profile stays");
        assert!(!segs.iter().any(|(m, _)| *m == 0xED || *m == 0xFE));
        image::load_from_memory(&bytes).expect("the picture still decodes");
        assert!(!temp_beside(&p).exists(), "no temporary file left");
        let again = std::fs::metadata(&p).unwrap().modified().unwrap();
        assert!(strip(&p).unwrap().removed.is_empty(), "a second pass finds nothing to take away");
        assert_eq!(std::fs::metadata(&p).unwrap().modified().unwrap(), again, "and does not rewrite the file");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn stripping_a_png_takes_the_text_and_keeps_the_profile() {
        let d = temp_dir("strip-png");
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([1, 2, 3, 255]));
        let mut plain = std::io::Cursor::new(Vec::new());
        img.write_to(&mut plain, image::ImageFormat::Png).unwrap();
        let Container::Png(mut chunks) = Container::parse(Kind::Png, plain.get_ref()).unwrap() else { unreachable!() };
        chunks.insert(1, (*b"iCCP", b"name\0\0fake".to_vec()));
        chunks.insert(2, (*b"tEXt", b"Author\0me".to_vec()));
        chunks.insert(3, (*b"eXIf", tiff(1)));
        let p = d.join("a.png");
        std::fs::write(&p, Container::Png(chunks).to_bytes().unwrap()).unwrap();
        let report = strip(&p).unwrap();
        assert!(report.removed.contains(&"EXIF") && report.removed.contains(&"Comment"), "{report:?}");
        let bytes = std::fs::read(&p).unwrap();
        let Container::Png(chunks) = Container::parse(Kind::Png, &bytes).unwrap() else { unreachable!() };
        assert!(chunks.iter().any(|(k, _)| k == b"iCCP"));
        assert!(!chunks.iter().any(|(k, _)| k == b"tEXt" || k == b"eXIf"), "orientation 1: no EXIF is needed");
        image::load_from_memory(&bytes).expect("CRCs right, the picture decodes");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn dates_are_read_written_and_read_back() {
        let d = temp_dir("dates");
        let p = jpeg_with_everything(&d);
        let dates = read_dates(&p).unwrap();
        let get = |ds: &[DateField], k| ds.iter().find(|f| f.key == k).map(|f| f.value.format("%Y-%m-%d %H:%M:%S").to_string());
        assert_eq!(get(&dates, DateKey::ExifOriginal).as_deref(), Some("2020-01-02 03:04:05"));
        assert_eq!(dates.iter().find(|f| f.key == DateKey::ExifOriginal).unwrap().offset.as_deref(), Some("+02:00"));
        assert_eq!(get(&dates, DateKey::GpsDate).as_deref(), Some("2020-01-02 01:04:05"));
        assert_eq!(get(&dates, DateKey::XmpCreate).as_deref(), Some("2020-01-02 03:04:05"));
        assert_eq!(get(&dates, DateKey::XmpModify).as_deref(), Some("2021-06-07 08:09:10"));
        assert!(get(&dates, DateKey::FileModified).is_some() && get(&dates, DateKey::FileCreated).is_some());
        assert!(get(&dates, DateKey::ExifDigitized).is_none(), "a date the file does not carry is not listed");

        let when = NaiveDateTime::parse_from_str("2019-12-31 23:58:59", "%Y-%m-%d %H:%M:%S").unwrap();
        let changes: Vec<_> = [DateKey::ExifOriginal, DateKey::ExifModified, DateKey::GpsDate, DateKey::XmpCreate, DateKey::XmpModify, DateKey::FileModified]
            .into_iter()
            .map(|k| (k, when))
            .collect();
        write_dates(&p, &changes).unwrap();
        let after = read_dates(&p).unwrap();
        for (k, _) in &changes {
            assert_eq!(get(&after, *k).as_deref(), Some("2019-12-31 23:58:59"), "{k:?}");
        }
        let bytes = std::fs::read(&p).unwrap();
        let xmp = Container::parse(Kind::Jpeg, &bytes).unwrap().xmp().unwrap().1;
        assert!(xmp.contains(r#"xmp:CreateDate="2019-12-31T23:58:59+02:00""#), "the zone stays: {xmp}");
        image::load_from_memory(&bytes).expect("the picture still decodes");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn shifting_moves_every_date() {
        let t = NaiveDateTime::parse_from_str("2020-01-01 23:30:00", "%Y-%m-%d %H:%M:%S").unwrap();
        let fields = vec![DateField { key: DateKey::ExifOriginal, value: t, offset: None }, DateField { key: DateKey::FileModified, value: t, offset: None }];
        let moved = shift_all(&fields, chrono::Duration::hours(2));
        assert_eq!(moved.len(), 2);
        assert!(moved.iter().all(|(_, v)| v.format("%Y-%m-%d %H:%M").to_string() == "2020-01-02 01:30"));
    }

    #[test]
    fn xmp_dates_of_every_shape_are_read() {
        assert_eq!(parse_xmp_date("2024-05-03T10:11:12.345+02:00").unwrap().1.as_deref(), Some("+02:00"));
        assert_eq!(parse_xmp_date("2024-05-03T10:11:12Z").unwrap().1.as_deref(), Some("Z"));
        assert_eq!(parse_xmp_date("2024-05-03T10:11-05:00").unwrap().1.as_deref(), Some("-05:00"));
        assert!(parse_xmp_date("2024-05-03").unwrap().1.is_none());
        assert!(parse_xmp_date("not a date").is_none());
    }

    #[test]
    fn other_files_have_only_their_own_dates() {
        let d = temp_dir("other");
        let p = d.join("a.txt");
        std::fs::write(&p, "x").unwrap();
        assert!(!supported(&p));
        assert!(read_dates(&p).unwrap().iter().all(|f| f.key.is_file_date()));
        assert!(strip(&p).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
