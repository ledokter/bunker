//! Settings › Advanced › "Let agents drive BUNKER": the tools agents (Claude Code, Hermes, pi through `bunker --mcp`) and scripts
//! (`bunker call`) ask the running BUNKER for, over `rf_win::agentpipe`. Decisions D-43 and D-57 to D-66 of the project's register.
//!
//! A request is `{"tool": "<name>", "args": {...}}`, its answer `{"ok": true, "result": ...}` or `{"ok": false, "error": "..."}`.
//! The tools and their arguments are listed by [`catalog`], which `bunker --mcp` hands to the agent as they are.
//!
//! SAFETY. Off by default. Every path a tool is given or finds must lie inside the drives and folders the user ticked
//! ([`allowed`]: resolved first, so a junction or a ".." cannot lead out of them); nothing is allowed while none is ticked. This first
//! set of tools only reads (and shows a folder in a window). Each request is written to the agents' journal (`agents\requests.jsonl`
//! in the app folder), with its answer's outcome and its time. A file's content is data for the agent, never an order to BUNKER:
//! no tool reads instructions from what it finds.

use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use gpui_kit::App;
use parking_lot::RwLock;
use serde_json::{Value, json};

/// Whether the switch is on now.
static ON: AtomicBool = AtomicBool::new(false);
/// Whether the pipe was started in this process.
static STARTED: AtomicBool = AtomicBool::new(false);
/// The drives and folders the user ticked, as given (the settings keep them as text).
static ROOTS: RwLock<Vec<PathBuf>> = RwLock::new(Vec::new());

/// Work that needs the interface's thread (the open windows, opening a folder), sent from a request's thread.
type UiJob = Box<dyn FnOnce(&mut App) -> Value + Send>;
static UI: RwLock<Option<futures::channel::mpsc::UnboundedSender<(UiJob, std::sync::mpsc::Sender<Value>)>>> = RwLock::new(None);

/// Follows the settings. The pipe is served even while the switch is off, answering only that it is off: an agent then hears at once
/// why it cannot go on, instead of waiting for a BUNKER that would never answer.
pub fn apply(on: bool, roots: &[String], cx: &mut App) {
    *ROOTS.write() = roots.iter().map(PathBuf::from).collect();
    ON.store(on, Ordering::Relaxed);
    if STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<(UiJob, std::sync::mpsc::Sender<Value>)>();
    *UI.write() = Some(tx);
    if !rf_win::agentpipe::serve(answer) {
        log::warn!("agents: the pipe could not be started");
        STARTED.store(false, Ordering::Relaxed);
        return;
    }
    cx.spawn(async move |cx| {
        use futures::StreamExt;
        while let Some((job, back)) = rx.next().await {
            let v = cx.update(|cx| job(cx));
            let _ = back.send(v);
        }
    })
    .detach();
}

/// Runs `job` on the interface's thread and waits for it at most 5 s.
fn on_ui(job: impl FnOnce(&mut App) -> Value + Send + 'static) -> Result<Value, String> {
    let (back, got) = std::sync::mpsc::channel();
    let sent = UI.read().as_ref().is_some_and(|tx| tx.unbounded_send((Box::new(job), back)).is_ok());
    if !sent {
        return Err("BUNKER is closing".into());
    }
    got.recv_timeout(Duration::from_secs(5)).map_err(|_| "BUNKER's window did not answer".to_string())
}

/// One request's answer (the pipe's thread for this request calls it).
fn answer(request: String) -> String {
    // (a request keeps a BUNKER started without a window for agents from leaving: see search_pipe::watch_idle)
    crate::search_pipe::touch();
    let start = Instant::now();
    let parsed: Result<Value, _> = serde_json::from_str(&request);
    let (tool, args) = match &parsed {
        Ok(v) => (v.get("tool").and_then(Value::as_str).unwrap_or("").to_string(), v.get("args").cloned().unwrap_or(json!({}))),
        Err(_) => (String::new(), json!({})),
    };
    let outcome = if parsed.is_err() {
        Err("the request is not JSON".to_string())
    } else if !ON.load(Ordering::Relaxed) {
        Err("Agents may not drive BUNKER: Settings > Advanced > 'Let agents drive BUNKER' is off".to_string())
    } else {
        run(&tool, &args)
    };
    journal(&tool, &args, &outcome, start.elapsed());
    match outcome {
        Ok(result) => json!({ "ok": true, "result": result }).to_string(),
        Err(error) => json!({ "ok": false, "error": error }).to_string(),
    }
}

fn run(tool: &str, args: &Value) -> Result<Value, String> {
    match tool {
        "list_drives" => Ok(list_drives()),
        "list_folder" => list_folder(args),
        "file_info" => file_info(args),
        "hash" => hash(args),
        "search" => search(args),
        "get_state" => on_ui(|cx| serde_json::from_str(&crate::state_api::json(cx)).unwrap_or(Value::Null)),
        "open_in_bunker" => open_in_bunker(args),
        "" => Err("no tool given".into()),
        other => Err(format!("unknown tool '{other}'")),
    }
}

/// The tools, as `bunker --mcp` lists them to agents (name, what it does, its arguments as JSON Schema).
pub fn catalog() -> Value {
    let path = json!({ "type": "string", "description": "An absolute Windows path, such as C:\\Users\\me\\Documents" });
    json!([
        {
            "name": "list_drives",
            "description": "The drives of this PC (letter, label, file system, size, free space) and whether agents may act on each. Only ticked drives and folders can be read.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "list_folder",
            "description": "The entries of a folder: name, path, folder or file, size, last change. Optional filter on the name (* and ? wildcards).",
            "inputSchema": { "type": "object", "required": ["path"], "properties": {
                "path": path,
                "pattern": { "type": "string", "description": "Only names matching this, such as *.pdf" },
                "include_hidden": { "type": "boolean" },
                "limit": { "type": "integer", "description": "At most this many entries (default 2000)" }
            } }
        },
        {
            "name": "file_info",
            "description": "Everything about one file or folder: size, creation / change / access dates, attributes, and for pictures the dates in their metadata (EXIF date taken, XMP, GPS).",
            "inputSchema": { "type": "object", "required": ["path"], "properties": { "path": path } }
        },
        {
            "name": "hash",
            "description": "The fingerprints of a file: MD5, SHA-1, SHA-256, SHA-384, SHA-512, CRC32.",
            "inputSchema": { "type": "object", "required": ["path"], "properties": { "path": path } }
        },
        {
            "name": "search",
            "description": "Finds files and folders under a folder by name, type, size and dates. Uses BUNKER's name index (milliseconds on whole drives) when the folder is indexed, else walks the folder. Every filter is optional and they combine.",
            "inputSchema": { "type": "object", "properties": {
                "root": { "type": "string", "description": "Where to search; default: every ticked drive and folder" },
                "name": { "type": "string", "description": "Part of the name, or a pattern with * and ?" },
                "extensions": { "type": "array", "items": { "type": "string" }, "description": "Such as [\"pdf\", \"docx\"]" },
                "kind": { "type": "string", "enum": ["file", "folder", "picture", "video", "audio", "document", "archive", "code", "program"] },
                "min_size": { "type": "integer", "description": "Bytes" },
                "max_size": { "type": "integer", "description": "Bytes" },
                "modified_after": { "type": "string", "description": "YYYY-MM-DD or YYYY-MM-DDTHH:MM:SS, local time" },
                "modified_before": { "type": "string" },
                "created_after": { "type": "string" },
                "created_before": { "type": "string" },
                "taken_after": { "type": "string", "description": "Pictures: the date taken in their metadata (slower: each candidate is read)" },
                "taken_before": { "type": "string" },
                "include_hidden": { "type": "boolean" },
                "limit": { "type": "integer", "description": "At most this many results (default 1000, at most 100000)" }
            } }
        },
        {
            "name": "get_state",
            "description": "BUNKER's open windows: their tabs, each tab's folder and the selected files.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "open_in_bunker",
            "description": "Shows a folder (or the folder of a file, with the file selected) in a BUNKER window, to let the user see a result.",
            "inputSchema": { "type": "object", "required": ["path"], "properties": { "path": path } }
        }
    ])
}

// ---------------------------------------------------------------------------------------------------------------------------------
// where agents may go

/// `path` made absolute and plain: "." and ".." worked out, the `\\?\` prefix dropped; the real place when it exists (a junction or a
/// link followed), so that the check below is made on where the path really leads.
fn resolve(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err(format!("not an absolute path: {}", path.display()));
    }
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| {
        let mut out = PathBuf::new();
        for c in path.components() {
            match c {
                Component::ParentDir => {
                    out.pop();
                }
                Component::CurDir => {}
                c => out.push(c),
            }
        }
        out
    });
    Ok(plain(&real))
}

fn plain(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).to_string())
}

/// Whether `inner` is `outer` or inside it (Windows: letters' case does not count; whole names only, "C:\Photos2" is not in
/// "C:\Photos").
fn inside(inner: &Path, outer: &Path) -> bool {
    let a: Vec<String> = inner.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
    let b: Vec<String> = outer.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).filter(|c| c != "\\").collect();
    let a: Vec<String> = a.into_iter().filter(|c| c != "\\").collect();
    !b.is_empty() && a.len() >= b.len() && a[..b.len()] == b[..]
}

/// The ticked drives and folders, each resolved.
fn roots() -> Vec<PathBuf> {
    ROOTS.read().iter().filter_map(|r| resolve(r).ok()).collect()
}

/// `path` resolved, if agents may go there; else why not.
fn allowed(path: &str) -> Result<PathBuf, String> {
    let p = resolve(Path::new(path))?;
    let roots = roots();
    if roots.is_empty() {
        return Err("no drive or folder is ticked for agents yet (Settings > Advanced > 'Let agents drive BUNKER')".into());
    }
    if roots.iter().any(|r| inside(&p, r)) {
        Ok(p)
    } else {
        Err(format!("{} is outside the drives and folders ticked for agents", p.display()))
    }
}

fn arg_path(args: &Value) -> Result<PathBuf, String> {
    let p = args.get("path").and_then(Value::as_str).ok_or("'path' is missing")?;
    allowed(p)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the tools

fn list_drives() -> Value {
    let roots = roots();
    let drives: Vec<Value> = rf_win::drives::list_drives()
        .into_iter()
        .map(|d| {
            let root = plain(&d.root);
            json!({
                "root": root.display().to_string(),
                "label": d.label,
                "file_system": d.fs,
                "kind": format!("{:?}", d.kind).to_lowercase(),
                "external": d.external,
                "total_bytes": d.total,
                "free_bytes": d.free,
                "agents_allowed": roots.iter().any(|r| inside(&root, r)),
                "agents_allowed_folders": roots.iter().filter(|r| inside(r, &root) && !inside(&root, r)).map(|r| r.display().to_string()).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!(drives)
}

fn time_text(t: std::io::Result<SystemTime>) -> Value {
    match t {
        Ok(t) => json!(chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%dT%H:%M:%S").to_string()),
        Err(_) => Value::Null,
    }
}

fn entry(path: &Path, md: &std::fs::Metadata) -> Value {
    json!({
        "name": path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string()),
        "path": path.display().to_string(),
        "is_folder": md.is_dir(),
        "size": if md.is_dir() { Value::Null } else { json!(md.len()) },
        "modified": time_text(md.modified()),
    })
}

fn is_hidden(md: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    md.file_attributes() & 0x2 != 0
}

fn list_folder(args: &Value) -> Result<Value, String> {
    let dir = arg_path(args)?;
    let pattern = args.get("pattern").and_then(Value::as_str).map(str::to_lowercase);
    let hidden = args.get("include_hidden").and_then(Value::as_bool).unwrap_or(false);
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(2000).min(100_000) as usize;
    let rd = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut out = Vec::new();
    let mut more = false;
    for e in rd.flatten() {
        let Ok(md) = e.metadata() else { continue };
        if !hidden && is_hidden(&md) {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_lowercase();
        if pattern.as_deref().is_some_and(|p| !name_matches(&name, p)) {
            continue;
        }
        if out.len() == limit {
            more = true;
            break;
        }
        out.push(entry(&e.path(), &md));
    }
    Ok(json!({ "folder": dir.display().to_string(), "entries": out, "truncated": more }))
}

fn file_info(args: &Value) -> Result<Value, String> {
    use std::os::windows::fs::MetadataExt;
    let p = arg_path(args)?;
    let md = std::fs::metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let a = md.file_attributes();
    let mut v = entry(&p, &md);
    v["created"] = time_text(md.created());
    v["accessed"] = time_text(md.accessed());
    v["extension"] = json!(p.extension().map(|e| e.to_string_lossy().to_lowercase()));
    v["attributes"] = json!({
        "read_only": a & 0x1 != 0, "hidden": a & 0x2 != 0, "system": a & 0x4 != 0, "archive": a & 0x20 != 0,
        "compressed": a & 0x800 != 0, "encrypted": a & 0x4000 != 0, "reparse_point": a & 0x400 != 0, "offline": a & 0x1000 != 0,
    });
    if md.is_file() && rf_win::metadata::supported(&p) {
        if let Ok(dates) = rf_win::metadata::read_dates(&p) {
            let m: serde_json::Map<String, Value> = dates
                .into_iter()
                .filter(|d| !d.key.is_file_date())
                .map(|d| (format!("{:?}", d.key), json!(d.value.format("%Y-%m-%dT%H:%M:%S").to_string())))
                .collect();
            v["metadata_dates"] = Value::Object(m);
        }
    }
    Ok(v)
}

fn hash(args: &Value) -> Result<Value, String> {
    let p = arg_path(args)?;
    let h = rf_win::hash::compute(&p, &mut |_, _| {}, &|| false).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(json!({ "path": p.display().to_string(), "size": h.size, "md5": h.md5, "sha1": h.sha1, "sha256": h.sha256, "sha384": h.sha384, "sha512": h.sha512, "crc32": h.crc32 }))
}

fn open_in_bunker(args: &Value) -> Result<Value, String> {
    let p = arg_path(args)?;
    if !p.exists() {
        return Err(format!("{} does not exist", p.display()));
    }
    let msg = if p.is_dir() { p.display().to_string() } else { format!("{}{}", crate::workspace::SELECT_TAB_PREFIX, p.display()) };
    on_ui(move |cx| {
        crate::workspace::route_ipc(msg, cx);
        json!(true)
    })?;
    Ok(json!({ "shown": p.display().to_string() }))
}

// ---------------------------------------------------------------------------------------------------------------------------------
// search

/// Whether `name` (lower case) matches `pattern` (lower case): `*` and `?` wildcards; without any, part of the name.
fn name_matches(name: &str, pattern: &str) -> bool {
    if !pattern.contains(['*', '?']) {
        return name.contains(pattern);
    }
    fn go(n: &[char], p: &[char]) -> bool {
        match (p.first(), n.first()) {
            (None, None) => true,
            (None, Some(_)) => false,
            (Some('*'), _) => go(n, &p[1..]) || (!n.is_empty() && go(&n[1..], p)),
            (Some('?'), Some(_)) => go(&n[1..], &p[1..]),
            (Some(a), Some(b)) => a == b && go(&n[1..], &p[1..]),
            (Some(_), None) => false,
        }
    }
    let n: Vec<char> = name.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    go(&n, &p)
}

fn family(kind: &str) -> Option<&'static [&'static str]> {
    Some(match kind {
        "picture" => &["jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "heic", "heif", "avif", "jxl", "raw", "cr2", "cr3", "nef", "arw", "dng", "orf", "rw2", "svg", "ico", "psd"],
        "video" => &["mp4", "mkv", "mov", "avi", "wmv", "webm", "m4v", "mpg", "mpeg", "ts", "mts", "m2ts", "3gp", "flv"],
        "audio" => &["mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "wma", "aiff", "alac", "mid", "midi"],
        "document" => &["pdf", "doc", "docx", "odt", "rtf", "txt", "md", "xls", "xlsx", "ods", "csv", "ppt", "pptx", "odp", "epub", "msg", "eml"],
        "archive" => &["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "zst", "iso", "cab"],
        "code" => &["rs", "py", "js", "ts", "tsx", "jsx", "go", "c", "h", "cpp", "hpp", "cs", "java", "kt", "swift", "php", "rb", "sh", "ps1", "bat", "cmd", "html", "css", "json", "toml", "yaml", "yml", "xml", "sql"],
        "program" => &["exe", "msi", "msix", "appx", "dll", "sys", "com", "scr"],
        _ => return None,
    })
}

/// A date argument: "YYYY-MM-DD" (the start of that day) or "YYYY-MM-DDTHH:MM:SS", local time.
fn date_arg(args: &Value, key: &str) -> Result<Option<chrono::NaiveDateTime>, String> {
    let Some(s) = args.get(key).and_then(Value::as_str) else { return Ok(None) };
    let s = s.trim();
    chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S"))
        .or_else(|_| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").map(|d| d.and_hms_opt(0, 0, 0).unwrap_or_default()))
        .map(Some)
        .map_err(|_| format!("'{key}': '{s}' is not YYYY-MM-DD or YYYY-MM-DDTHH:MM:SS"))
}

fn local(t: std::io::Result<SystemTime>) -> Option<chrono::NaiveDateTime> {
    t.ok().map(|t| chrono::DateTime::<chrono::Local>::from(t).naive_local())
}

struct Filter {
    name: Option<String>,
    exts: Vec<String>,
    folders: Option<bool>,
    min_size: Option<u64>,
    max_size: Option<u64>,
    modified: (Option<chrono::NaiveDateTime>, Option<chrono::NaiveDateTime>),
    created: (Option<chrono::NaiveDateTime>, Option<chrono::NaiveDateTime>),
    taken: (Option<chrono::NaiveDateTime>, Option<chrono::NaiveDateTime>),
    hidden: bool,
}

fn within(v: Option<chrono::NaiveDateTime>, (after, before): (Option<chrono::NaiveDateTime>, Option<chrono::NaiveDateTime>)) -> bool {
    if after.is_none() && before.is_none() {
        return true;
    }
    let Some(v) = v else { return false };
    after.is_none_or(|a| v >= a) && before.is_none_or(|b| v < b)
}

impl Filter {
    fn from(args: &Value) -> Result<Filter, String> {
        let mut exts: Vec<String> = args
            .get("extensions")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(|e| e.trim_start_matches('.').to_lowercase()).collect())
            .unwrap_or_default();
        let mut folders = None;
        if let Some(k) = args.get("kind").and_then(Value::as_str) {
            match k {
                "file" => folders = Some(false),
                "folder" => folders = Some(true),
                k => {
                    let f = family(k).ok_or(format!("'kind': unknown kind '{k}'"))?;
                    folders = Some(false);
                    if exts.is_empty() {
                        exts = f.iter().map(|s| s.to_string()).collect();
                    } else {
                        exts.retain(|e| f.contains(&e.as_str()));
                    }
                }
            }
        }
        Ok(Filter {
            name: args.get("name").and_then(Value::as_str).map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()),
            exts,
            folders,
            min_size: args.get("min_size").and_then(Value::as_u64),
            max_size: args.get("max_size").and_then(Value::as_u64),
            modified: (date_arg(args, "modified_after")?, date_arg(args, "modified_before")?),
            created: (date_arg(args, "created_after")?, date_arg(args, "created_before")?),
            taken: (date_arg(args, "taken_after")?, date_arg(args, "taken_before")?),
            hidden: args.get("include_hidden").and_then(Value::as_bool).unwrap_or(false),
        })
    }

    /// The test on the name alone (cheap, before any metadata is read).
    fn name_ok(&self, path: &Path) -> bool {
        let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        if self.name.as_deref().is_some_and(|p| !name_matches(&name, p)) {
            return false;
        }
        if !self.exts.is_empty() {
            let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if !self.exts.contains(&ext) {
                return false;
            }
        }
        true
    }

    fn rest_ok(&self, path: &Path, md: &std::fs::Metadata) -> Result<Option<Value>, ()> {
        if !self.hidden && is_hidden(md) {
            return Err(());
        }
        if self.folders.is_some_and(|f| f != md.is_dir()) || (!self.exts.is_empty() && md.is_dir()) {
            return Err(());
        }
        if self.min_size.is_some_and(|m| md.is_dir() || md.len() < m) || self.max_size.is_some_and(|m| md.is_dir() || md.len() > m) {
            return Err(());
        }
        if !within(local(md.modified()), self.modified) || !within(local(md.created()), self.created) {
            return Err(());
        }
        if self.taken.0.is_none() && self.taken.1.is_none() {
            return Ok(None);
        }
        let taken = rf_win::metadata::read_dates(path)
            .ok()
            .and_then(|d| d.into_iter().find(|f| matches!(f.key, rf_win::metadata::DateKey::ExifOriginal)).map(|f| f.value));
        if within(taken, self.taken) { Ok(taken.map(|t| json!(t.format("%Y-%m-%dT%H:%M:%S").to_string()))) } else { Err(()) }
    }
}

/// The most entries a walk looks at, and the longest it walks, when the folder is not in the name index.
const WALK_MOST: usize = 5_000_000;
const WALK_LONGEST: Duration = Duration::from_secs(120);

fn search(args: &Value) -> Result<Value, String> {
    let f = Filter::from(args)?;
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(1000).clamp(1, 100_000) as usize;
    let under: Vec<PathBuf> = match args.get("root").and_then(Value::as_str) {
        Some(r) => vec![allowed(r)?],
        None => {
            let r = roots();
            if r.is_empty() {
                return Err("no drive or folder is ticked for agents yet".into());
            }
            r
        }
    };
    let mut found = Vec::new();
    let mut how = Vec::new();
    let mut truncated = false;
    for root in &under {
        // the index first: its own pattern for the name (or every entry), the other tests on what it gives
        let pattern = match (&f.name, f.exts.as_slice()) {
            (Some(n), _) => n.clone(),
            (None, [one]) => format!("*.{one}"),
            _ => "*".to_string(),
        };
        let candidates: Box<dyn Iterator<Item = PathBuf>> = match rf_win::indexer::search(&pattern, root, f.hidden, WALK_MOST) {
            Some(hits) => {
                how.push(json!({ "root": root.display().to_string(), "by": "index" }));
                Box::new(hits.into_iter())
            }
            None => {
                how.push(json!({ "root": root.display().to_string(), "by": "walk" }));
                Box::new(walk(root.clone(), f.hidden))
            }
        };
        let roots_now = roots();
        for p in candidates {
            if found.len() == limit {
                truncated = true;
                break;
            }
            if !f.name_ok(&p) {
                continue;
            }
            // (a hit of the index may lie under a junction leading out of the ticked places: checked as any path is)
            if !roots_now.iter().any(|r| inside(&p, r)) {
                continue;
            }
            let Ok(md) = std::fs::metadata(&p) else { continue };
            if let Ok(taken) = f.rest_ok(&p, &md) {
                let mut v = entry(&p, &md);
                if let Some(t) = taken {
                    v["taken"] = t;
                }
                found.push(v);
            }
        }
        if truncated {
            break;
        }
    }
    Ok(json!({ "results": found, "count": found.len(), "truncated": truncated, "searched": how }))
}

/// Every entry under `root`, depth first, not entering links or junctions; at most [`WALK_MOST`] entries and [`WALK_LONGEST`].
fn walk(root: PathBuf, hidden: bool) -> impl Iterator<Item = PathBuf> {
    let start = Instant::now();
    let mut stack = vec![root];
    let mut pending: Vec<PathBuf> = Vec::new();
    let mut seen = 0usize;
    std::iter::from_fn(move || {
        loop {
            if let Some(p) = pending.pop() {
                return Some(p);
            }
            if seen >= WALK_MOST || start.elapsed() >= WALK_LONGEST {
                return None;
            }
            let dir = stack.pop()?;
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                seen += 1;
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_symlink() {
                    continue;
                }
                let p = e.path();
                if ft.is_dir() {
                    let skip = !hidden && e.metadata().is_ok_and(|m| is_hidden(&m));
                    if !skip {
                        stack.push(p.clone());
                    }
                }
                pending.push(p);
            }
        }
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the journal

/// The longest the journal grows before it becomes `requests.old.jsonl` (one older generation kept).
const JOURNAL_MOST: u64 = 5 << 20;

fn journal(tool: &str, args: &Value, outcome: &Result<Value, String>, took: Duration) {
    let Some(dir) = crate::settings::app_dir().map(|d| d.join("agents")) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("requests.jsonl");
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > JOURNAL_MOST) {
        let _ = std::fs::rename(&file, dir.join("requests.old.jsonl"));
    }
    let mut a = args.to_string();
    if a.len() > 2000 {
        let mut cut = 2000;
        while !a.is_char_boundary(cut) {
            cut -= 1;
        }
        a.truncate(cut);
        a.push('…');
    }
    let line = json!({
        "time": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%.3f").to_string(),
        "tool": tool,
        "args": a,
        "ok": outcome.is_ok(),
        "error": outcome.as_ref().err(),
        "ms": took.as_millis() as u64,
    });
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&file) {
        let _ = writeln!(f, "{line}");
    }
}

/// The journal file, for the settings' "Show in folder".
pub fn journal_path() -> Option<PathBuf> {
    crate::settings::app_dir().map(|d| d.join("agents").join("requests.jsonl"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_by_part_or_by_pattern() {
        assert!(name_matches("facture vermeille.pdf", "vermeille"));
        assert!(name_matches("facture vermeille.pdf", "*.pdf"));
        assert!(name_matches("img_0012.jpg", "img_00??.jpg"));
        assert!(!name_matches("img_0012.jpeg", "*.jpg"));
        assert!(name_matches("a.b.c", "*.*.c"));
    }

    #[test]
    fn inside_is_by_whole_names_and_any_case() {
        assert!(inside(Path::new(r"C:\Photos\2024\a.jpg"), Path::new(r"c:\photos")));
        assert!(inside(Path::new(r"C:\Photos"), Path::new(r"C:\Photos")));
        assert!(!inside(Path::new(r"C:\Photos2\a.jpg"), Path::new(r"C:\Photos")));
        assert!(inside(Path::new(r"D:\x"), Path::new(r"D:\")));
        assert!(!inside(Path::new(r"D:\x"), Path::new(r"C:\")));
    }

    #[test]
    fn dot_dot_cannot_lead_out() {
        let p = resolve(Path::new(r"C:\Photos\..\Windows\System32\zz-not-there")).unwrap();
        assert!(!inside(&p, Path::new(r"C:\Photos")));
        assert!(inside(&p, Path::new(r"C:\Windows")));
    }

    #[test]
    fn nothing_is_allowed_while_nothing_is_ticked() {
        *ROOTS.write() = Vec::new();
        assert!(allowed(r"C:\Windows").is_err());
    }

    #[test]
    fn dates_are_read_as_days_or_times() {
        let a = json!({ "modified_after": "2025-03-04", "modified_before": "2025-03-04T21:07:55" });
        assert_eq!(date_arg(&a, "modified_after").unwrap().unwrap().to_string(), "2025-03-04 00:00:00");
        assert_eq!(date_arg(&a, "modified_before").unwrap().unwrap().to_string(), "2025-03-04 21:07:55");
        assert!(date_arg(&json!({ "modified_after": "hier" }), "modified_after").is_err());
    }

    #[test]
    fn a_kind_gives_its_extensions() {
        let f = Filter::from(&json!({ "kind": "picture" })).unwrap();
        assert!(f.exts.contains(&"jpg".to_string()));
        assert_eq!(f.folders, Some(false));
        assert!(Filter::from(&json!({ "kind": "nope" })).is_err());
    }

    #[test]
    fn the_catalog_names_every_tool_run_knows() {
        for t in catalog().as_array().unwrap() {
            let name = t["name"].as_str().unwrap();
            let err = run(name, &json!({})).err().unwrap_or_default();
            assert!(!err.starts_with("unknown tool"), "{name}");
        }
    }
}
