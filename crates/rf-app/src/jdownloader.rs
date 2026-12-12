//! JDownloader 2, the download manager rustyfiles installs and keeps up to date — it takes HyperDownload's place (our own program
//! that did the same thing, removed from the add-ons: one download manager, the one that is already maintained). Like the add-ons it
//! is a separate program of its own, never code loaded into rustyfiles.
//!
//! Everything rustyfiles does with it goes through JDownloader's own local HTTP API, `http://127.0.0.1:3128` — its "deprecated" web
//! interface, switched on in its settings so that it listens on this PC only: whether an update is available, and the order to
//! install one (JDownloader closes, updates and restarts itself; installing it in the first place is winget's work). The API does
//! not say what an update contains, so what changed is read out of JDownloader's `build.json` — every component's `Revision` —
//! before and after the update, and remembered in a small history file next to the settings.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::i18n::tx;

/// JDownloader's winget package: the official installer, hosted by installer.jdownloader.org (winget checks its SHA-256).
pub(crate) const WINGET_ID: &str = "AppWork.JDownloader";

/// JDownloader's local API (`deprecatedapilocalhostonly`: this PC only).
const API: &str = "http://127.0.0.1:3128";

/// Where JDownloader 2 is installed: the first of its two usual places that has the program. Reads the disk, so it is called away
/// from the interface thread.
pub(crate) fn install_dir() -> Option<PathBuf> {
    // (JDownloader installs itself into %LOCALAPPDATA% by default; "for all users" goes to Program Files)
    let mut places: Vec<PathBuf> = std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("JDownloader 2.0")).into_iter().collect();
    places.push(PathBuf::from(r"C:\Program Files\JDownloader"));
    places.into_iter().find(|d| d.join("JDownloader2.exe").is_file())
}

/// What JDownloader's `build.json` says: when it was built and every component's revision.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Build {
    /// `buildDate` as it stands ("" when the file has none).
    pub date: String,
    /// Every `<something>Revision` field, the name without the suffix, by name.
    pub components: Vec<(String, i64)>,
}

/// Reads `build.json`'s words: `buildDate`, and every field whose name ends in `Revision` (the name without it), by name.
pub(crate) fn parse_build(json: &str) -> Option<Build> {
    let obj = serde_json::from_str::<serde_json::Value>(json).ok()?.as_object()?.clone();
    let date = obj.get("buildDate").and_then(|d| d.as_str()).unwrap_or("").to_string();
    let mut components: Vec<(String, i64)> = obj.iter().filter_map(|(k, v)| Some((k.strip_suffix("Revision")?.to_string(), v.as_i64()?))).collect();
    components.sort_by(|a, b| a.0.cmp(&b.0));
    Some(Build { date, components })
}

/// JDownloader's own revision (the `JDownloaderRevision` field): the one the update history shows first.
pub(crate) fn core_revision(b: &Build) -> Option<i64> {
    b.components.iter().find(|(n, _)| n == "JDownloader").map(|(_, r)| *r)
}

/// The installed copy's `build.json`. Reads the disk, so it is called away from the interface thread.
pub(crate) fn read_build(dir: &Path) -> Option<Build> {
    parse_build(&std::fs::read_to_string(dir.join("build.json")).ok()?)
}

/// Puts the local API's two switches on in JDownloader's API settings, keeping every other key: `deprecatedapienabled` (the API
/// itself) and `deprecatedapilocalhostonly` (this PC only). Empty or invalid text — the file is not there until the API is used —
/// becomes an object with just the two keys. Says whether the text changed; the unchanged text comes back as it is, so a settings
/// file that is already right is not rewritten.
pub(crate) fn enable_api_json(text: &str) -> (String, bool) {
    let Some(mut map) = serde_json::from_str::<serde_json::Value>(text).ok().and_then(|v| v.as_object().cloned()) else {
        return (r#"{"deprecatedapienabled":true,"deprecatedapilocalhostonly":true}"#.to_string(), true);
    };
    let on = |k: &str| map.get(k).and_then(|v| v.as_bool()) == Some(true);
    if on("deprecatedapienabled") && on("deprecatedapilocalhostonly") {
        return (text.to_string(), false);
    }
    map.insert("deprecatedapienabled".into(), serde_json::Value::Bool(true));
    map.insert("deprecatedapilocalhostonly".into(), serde_json::Value::Bool(true));
    (serde_json::Value::Object(map).to_string(), true)
}

/// Writes the local API's settings if they are off, creating the `cfg` folder when there is none. JDownloader reads the file at its
/// start, so the API answers the next time it is opened (and [`start`] opens it right after this). Says whether the file was
/// written. Reads and writes the disk, so it is called away from the interface thread.
pub(crate) fn ensure_api_enabled(dir: &Path) -> Result<bool, String> {
    let file = dir.join("cfg").join("org.jdownloader.api.RemoteAPIConfig.json");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let (new, changed) = enable_api_json(&text);
    if !changed {
        return Ok(false);
    }
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", tx("cfg klasörü oluşturulamadı", "Could not create the cfg folder")))?;
    }
    std::fs::write(&file, new).map_err(|e| format!("{}: {e}", tx("JDownloader'ın ayarı yazılamadı", "Could not write JDownloader's setting")))?;
    Ok(true)
}

/// One call of JDownloader's local API: `/<namespace>/<method>` in GET, the answer's `data` (null when it has none).
fn api(path: &str, timeout: Duration) -> Result<serde_json::Value, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(timeout)).build().into();
    let mut r = agent.get(format!("{API}/{path}")).call().map_err(|e| e.to_string())?;
    let body = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(v.get("data").cloned().unwrap_or(serde_json::Value::Null))
}

/// Whether JDownloader is up and answers its local API. Talks to it, so it is called away from the interface thread.
pub(crate) fn running() -> bool {
    api("jd/getCoreRevision", Duration::from_secs(1)).is_ok()
}

/// Starts JDownloader and returns at once, without waiting (it reads the API settings [`ensure_api_enabled`] may have just
/// written). Talks to the shell, so it is called away from the interface thread.
pub(crate) fn start(dir: &Path) -> Result<(), String> {
    std::process::Command::new(dir.join("JDownloader2.exe"))
        .current_dir(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", tx("JDownloader açılamadı", "JDownloader could not be started")))
}

/// Waits until JDownloader is up (`up` true) or down, asking every 2 s; false when `limit` passed without that.
fn wait_until(up: bool, limit: Duration) -> bool {
    let end = std::time::Instant::now() + limit;
    loop {
        if running() == up {
            return true;
        }
        if std::time::Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// Installs JDownloader with winget (the official installer, its fingerprint checked), then makes sure the local API is on.
/// Blocking: it is called away from the interface thread.
pub(crate) fn install_blocking() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    // (winget writes its progress to the console; without this a console window flashes for it)
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("winget")
        .args(["install", "--id", WINGET_ID, "-e", "--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("{}: {e}", tx("winget başlatılamadı", "winget could not be started")))?;
    if !out.status.success() {
        // (the reason sits at the end of winget's output; the beginning is its spinner)
        let mut all = out.stdout;
        all.extend_from_slice(&out.stderr);
        let text = String::from_utf8_lossy(&all);
        let mut at = text.len().saturating_sub(400);
        while at > 0 && !text.is_char_boundary(at) {
            at -= 1;
        }
        return Err(format!("{} ({} {}): {}", tx("winget başarısız", "winget failed"), tx("kod", "code"), out.status.code().unwrap_or(-1), text[at..].trim()));
    }
    let dir = install_dir().ok_or_else(|| tx("Kurulum bitti ama JDownloader2.exe bulunamadı", "The install finished but JDownloader2.exe was not found").to_string())?;
    ensure_api_enabled(&dir).map(|_| ())
}

/// Looks for a JDownloader update: makes sure it is installed, open and answering (opening it if it is not), asks it to check, and
/// reads its answer. Blocking: it is called away from the interface thread.
pub(crate) fn check_blocking() -> Result<bool, String> {
    if !running() {
        let dir = install_dir().ok_or_else(|| tx("JDownloader kurulu değil", "JDownloader is not installed").to_string())?;
        ensure_api_enabled(&dir)?;
        start(&dir)?;
        // (JDownloader takes a moment to open; if it never answers, opening it once by hand is what makes it read the settings we
        // may have just written)
        if !wait_until(true, Duration::from_secs(120)) {
            return Err(tx("JDownloader açılmadı; bir kez elle başlatın.", "JDownloader did not come up; start it once by hand.").to_string());
        }
    }
    api("update/runUpdateCheck", Duration::from_secs(30)).map_err(|e| format!("{}: {e}", tx("Güncelleme araması başlatılamadı", "Could not start the update check")))?;
    // (JDownloader asks its servers in its own time; the answer is there a little later)
    std::thread::sleep(Duration::from_secs(15));
    api("update/isUpdateAvailable", Duration::from_secs(30))
        .map_err(|e| format!("{}: {e}", tx("Güncelleme sonucu okunamadı", "Could not read the update check's answer")))
        .map(|v| v.as_bool().unwrap_or(false))
}

/// One update that was installed: when it finished, and every component whose revision changed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct UpdateEntry {
    /// When the update finished, local time as "YYYY-MM-DD HH:MM".
    pub when: String,
    /// (component, revision before, revision after); a component that is new has 0 before.
    pub changes: Vec<(String, i64, i64)>,
}

/// What changed from one build to the next: the components whose revision moved (a new one has 0 before).
pub(crate) fn diff(before: &Build, after: &Build) -> Vec<(String, i64, i64)> {
    after
        .components
        .iter()
        .filter_map(|(name, rev)| {
            let old = before.components.iter().find(|(n, _)| n == name).map(|(_, r)| *r).unwrap_or(0);
            (old != *rev).then(|| (name.clone(), old, *rev))
        })
        .collect()
}

/// The update history's file, next to the settings.
fn history_path() -> Option<PathBuf> {
    crate::settings::path().and_then(|p| p.parent().map(|d| d.join("jdownloader-updates.json")))
}

/// The updates that have been installed, the newest first. Reads the disk, so it is called away from the interface thread.
pub(crate) fn history() -> Vec<UpdateEntry> {
    let Some(path) = history_path() else { return Vec::new() };
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Remembers one update (the last 50 are kept), the newest first.
fn push_history(e: &UpdateEntry) {
    let Some(path) = history_path() else { return };
    let mut list = history();
    list.insert(0, e.clone());
    list.truncate(50);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, serde_json::to_string_pretty(&list).unwrap_or_default());
}

/// Installs the update JDownloader is holding: it is told to restart and update (it closes, installs and comes back by itself),
/// and what changed is read out of `build.json` around it and remembered. Blocking: it is called away from the interface thread.
pub(crate) fn update_blocking() -> Result<UpdateEntry, String> {
    let dir = install_dir().ok_or_else(|| tx("JDownloader kurulu değil", "JDownloader is not installed").to_string())?;
    let before = read_build(&dir).ok_or_else(|| tx("JDownloader'ın build.json dosyası okunamadı", "Could not read JDownloader's build.json").to_string())?;
    // (JDownloader cuts the connection when it closes for the update: an error here is the normal case)
    let _ = api("update/restartAndUpdate", Duration::from_secs(30));
    if !wait_until(false, Duration::from_secs(60)) {
        return Err(tx("JDownloader güncelleme için kapanmadı", "JDownloader did not close for the update").to_string());
    }
    if !wait_until(true, Duration::from_secs(300)) {
        return Err(tx("JDownloader güncellemeden sonra açılmadı", "JDownloader did not come back up after the update").to_string());
    }
    let after = read_build(&dir).ok_or_else(|| tx("JDownloader'ın build.json dosyası okunamadı", "Could not read JDownloader's build.json").to_string())?;
    let e = UpdateEntry { when: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(), changes: diff(&before, &after) };
    push_history(&e);
    Ok(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// JDownloader's own `build.json`, as an installed copy has it (a timestamp that is not a revision, and eight components).
    const BUILD: &str = r#"{"JDownloaderServerOptionsRevision":6670,"buildTimestamp":1790102609117,"UpdateClientV2Revision":1061,"JDownloaderUpdaterRevision":5770,"AppWorkUtilsRevision":4055,"JDBrowserRevision":52119,"JDClosedRevision":1076,"MyJDownloaderClientRevision":49320,"buildDate":"Tue Sep 22 20:43:29 CEST 2026","JDownloaderRevision":50639}"#;

    #[test]
    fn build_json_is_read() {
        let b = parse_build(BUILD).unwrap();
        assert_eq!(b.date, "Tue Sep 22 20:43:29 CEST 2026");
        // (buildTimestamp is not a Revision; the names are without the suffix, by name)
        let names: Vec<&str> = b.components.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            ["AppWorkUtils", "JDBrowser", "JDClosed", "JDownloader", "JDownloaderServerOptions", "JDownloaderUpdater", "MyJDownloaderClient", "UpdateClientV2"]
        );
        assert_eq!(b.components.iter().find(|(n, _)| n == "JDownloader"), Some(&("JDownloader".to_string(), 50639)));
        assert_eq!(core_revision(&b), Some(50639));
        assert_eq!(parse_build("not json"), None);
    }

    #[test]
    fn api_settings_are_switched_on() {
        // already on: nothing changes, and the file's own words are not rewritten
        let on = r#"{"externinterfaceenabled":true,"deprecatedapienabled":true,"deprecatedapilocalhostonly":true,"jdanywhereapienabled":false,"externinterfacelocalhostonly":true}"#;
        let (text, changed) = enable_api_json(on);
        assert!(!changed);
        assert_eq!(text, on);
        // off: both switches go on, every other key stays as it was
        let (text, changed) = enable_api_json(r#"{"externinterfaceenabled":true,"deprecatedapienabled":false,"deprecatedapilocalhostonly":false,"jdanywhereapienabled":false}"#);
        assert!(changed);
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["deprecatedapienabled"], true);
        assert_eq!(v["deprecatedapilocalhostonly"], true);
        assert_eq!(v["externinterfaceenabled"], true);
        assert_eq!(v["jdanywhereapienabled"], false);
        assert_eq!(v.as_object().unwrap().len(), 4);
        // empty (the file is not there yet): just the two keys
        let (text, changed) = enable_api_json("");
        assert!(changed);
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["deprecatedapienabled"], true);
        assert_eq!(v["deprecatedapilocalhostonly"], true);
        assert_eq!(v.as_object().unwrap().len(), 2);
    }

    #[test]
    fn diff_lists_what_moved() {
        let b = |pairs: &[(&str, i64)]| Build { date: String::new(), components: pairs.iter().map(|(n, r)| (n.to_string(), *r)).collect() };
        let before = b(&[("JDownloader", 50639), ("AppWorkUtils", 4055)]);
        let after = b(&[("AppWorkUtils", 4055), ("JDBrowser", 52119), ("JDownloader", 50702)]);
        // (AppWorkUtils did not move, JDownloader did, JDBrowser is new)
        assert_eq!(
            diff(&before, &after),
            vec![("JDBrowser".to_string(), 0, 52119), ("JDownloader".to_string(), 50639, 50702)]
        );
        assert!(diff(&before, &before).is_empty());
    }
}
