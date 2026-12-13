//! The idle free-space wipe: a task in Windows' Task Scheduler that, when the PC has been idle a while, cleans the free space of
//! the disks — on an SSD by asking Windows to TRIM the whole volume, on a spinning disk by overwriting the free space with random
//! bytes (`rf_win::shred`) — so that what was deleted cannot be read back.
//!
//! The task runs `rustyfiles --wipe-free-space=<letter>` with administrator rights (TRIM asks for them); that start is answered
//! in `main` before anything else of the app is made, and its work is [`run_standalone`]. Making and removing the task goes
//! through an elevated `schtasks` ([`schedule`]): Windows asks for the rights once, at the switch in Settings.
//!
//! On a spinning disk the pass is only worth running when space was freed since the last one: the free bytes the last pass
//! covered hold nothing but its own random data, while what was freed since holds the remains of deleted files. The free space
//! after each pass is remembered per letter in `wipe-state.json` (the app's local folder), and the next pass runs only when
//! there is more free space than that.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use gpui_kit::assets::IconName as L;
use gpui_kit::*;

use crate::i18n::tx;
use crate::settings::Settings;
use crate::theme::Palette;

/// The task's name in the Task Scheduler (its own "rustyfiles" folder there).
const TASK: &str = r"rustyfiles\Nettoyage espace libre";
/// What the last pass left behind, per letter: `{ "C": <free bytes after the pass> }`.
const STATE_FILE: &str = "wipe-state.json";

/// The task's definition (Task Scheduler 1.2): this user with the highest rights — TRIM needs the administrator — whenever the
/// PC has been idle `minutes`, ends when the idleness does, never on battery, low priority, and one action per letter.
pub fn task_xml(exe: &Path, letters: &[char], minutes: u32) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let (exe, user) = (
        esc(&exe.to_string_lossy()),
        esc(&format!(r"{}\{}", std::env::var("USERDOMAIN").unwrap_or_default(), std::env::var("USERNAME").unwrap_or_default())),
    );
    let actions = letters.iter().map(|&l| format!("<Exec><Command>{exe}</Command><Arguments>--wipe-free-space={l}</Arguments></Exec>")).collect::<Vec<_>>().join("");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>rustyfiles: cleans the free space of the disks while the PC is idle (made and removed by rustyfiles' own Settings).</Description></RegistrationInfo>
  <Triggers><IdleTrigger><Enabled>true</Enabled></IdleTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>true</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>true</StopIfGoingOnBatteries>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings><Duration>PT{minutes}M</Duration><WaitTimeout>PT1H</WaitTimeout><StopOnIdleEnd>true</StopOnIdleEnd><RestartOnIdle>true</RestartOnIdle></IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>true</RunOnlyIfIdle>
    <ExecutionTimeLimit>PT8H</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">{actions}</Actions>
</Task>
"#
    )
}

/// Makes (or replaces) the task, or removes it (`enable` off). The task needs the administrator rights, so `schtasks` runs
/// elevated and Windows asks in its own prompt — once, here — and the answer is waited for. Blocking, prompt included: a
/// background thread only. A declined prompt is an error like any other; Settings puts its switch back and says why.
pub fn schedule(enable: bool, letters: &[char], minutes_idle: u32) -> anyhow::Result<()> {
    let schtasks = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows")).join(r"System32\schtasks.exe");
    if !enable {
        // removing a task that is not there is not an error (/F): the switch shows what is true
        return elevated_schtasks(&schtasks, &format!("/Delete /TN \"{TASK}\" /F"));
    }
    let exe = std::env::current_exe().map(|e| rf_win::package::launch_path(&e)).map_err(|e| anyhow::anyhow!("{e}"))?;
    // schtasks reads the file as UTF-16, the encoding the XML names: the BOM first
    let mut bytes = vec![0xFF, 0xFE];
    for u in task_xml(&exe, letters, minutes_idle).encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    let file = std::env::temp_dir().join(format!("rustyfiles-wipe-task-{}.xml", std::process::id()));
    std::fs::write(&file, &bytes).map_err(|e| anyhow::anyhow!("{e}"))?;
    let made = elevated_schtasks(&schtasks, &format!("/Create /TN \"{TASK}\" /XML \"{}\" /F", file.display()));
    let _ = std::fs::remove_file(&file);
    made
}

/// One `schtasks` run with administrator rights (Windows' own prompt, waited for).
fn elevated_schtasks(exe: &Path, args: &str) -> anyhow::Result<()> {
    match rf_elevate::win::run_elevated(exe, args) {
        rf_elevate::win::PromptResult::Ran(0) => Ok(()),
        rf_elevate::win::PromptResult::Ran(code) => anyhow::bail!("schtasks: {code}"),
        rf_elevate::win::PromptResult::Declined => anyhow::bail!("{}", tx("Windows'un yönetici izni istemi reddedildi.", "Windows' administrator prompt was declined.")),
        rf_elevate::win::PromptResult::NotStarted => anyhow::bail!("{}", tx("schtasks başlatılamadı.", "schtasks could not be started.")),
    }
}

/// The free space noted for `letter` after its last pass, if it ever had one. Tests never read the user's own file.
fn noted_free(letter: char) -> Option<u64> {
    if cfg!(test) {
        return None;
    }
    let raw = std::fs::read(crate::settings::local_data_dir()?.join(STATE_FILE)).ok()?;
    let map: BTreeMap<String, u64> = serde_json::from_slice(&raw).ok()?;
    map.get(&letter.to_string()).copied()
}

/// Notes `free` as what `letter`'s last pass ended with, keeping the other letters' notes.
fn note_free(letter: char, free: u64) {
    if cfg!(test) {
        return;
    }
    let Some(dir) = crate::settings::local_data_dir() else { return };
    let file = dir.join(STATE_FILE);
    let mut map: BTreeMap<String, u64> = std::fs::read(&file).ok().and_then(|raw| serde_json::from_slice(&raw).ok()).unwrap_or_default();
    map.insert(letter.to_string(), free);
    let _ = std::fs::create_dir_all(&dir);
    if let Err(e) = std::fs::write(&file, serde_json::to_vec(&map).unwrap_or_default()) {
        log::warn!("wipe: {} not written ({e})", file.display());
    }
}

/// `--wipe-free-space=X`, the scheduled task's work (see the module's HOW): no window is ever made. TRIM on an SSD; on a
/// spinning disk one pass over the free space, and only when space was freed since the last pass. Returns the exit code.
pub fn run_standalone(letter: char) -> i32 {
    let letter = letter.to_ascii_uppercase();
    let root = PathBuf::from(format!("{letter}:\\"));
    let r = match rf_win::shred::is_ssd(&root) {
        // an SSD erases its own freed cells when the system tells it to (TRIM): a pass of ours cannot reach them. `defrag /L`
        // tells it now — the one call that needs the rights the task runs with
        Some(true) => rf_win::shred::retrim(letter).map(|()| log::info!("wipe-free-space {letter}: SSD, trimmed")),
        Some(false) => wipe_hdd(letter, &root),
        // a disk that does not say what it is: never risk writing a whole SSD by accident
        None => {
            log::warn!("wipe-free-space {letter}: the disk's kind is unknown, nothing done");
            Ok(())
        }
    };
    match r {
        Ok(()) => 0,
        Err(e) => {
            log::warn!("wipe-free-space {letter}: {e:#}");
            1
        }
    }
}

/// One pass over a spinning disk's free space, when it is worth it: only after space was freed (see the module's WHY), which
/// the last pass's note tells. The note is then refreshed, whatever this pass did.
fn wipe_hdd(letter: char, root: &Path) -> anyhow::Result<()> {
    let free = rf_win::shred::free_space(root)?.free_bytes;
    let worth = match noted_free(letter) {
        Some(noted) if free <= noted => {
            log::info!("wipe-free-space {letter}: nothing freed since the last pass ({free} bytes free, {noted} noted)");
            false
        }
        _ => true,
    };
    if worth {
        // nothing cancels this run: the task's own limits (idle ended, eight hours) are its brake
        let cancel = AtomicBool::new(false);
        let last = Cell::new(0u64);
        const STEP: u64 = 4 * 1024 * 1024 * 1024;
        let written = rf_win::shred::wipe_free_space_hdd(root, &cancel, &|done, total| {
            // a line in the log every few GB, so a pass can be followed from the log afterwards
            if done / STEP != last.get() / STEP {
                last.set(done);
                log::info!("wipe-free-space {letter}: {} / {} GiB", done >> 30, total >> 30);
            }
        })?;
        log::info!("wipe-free-space {letter}: {written} bytes written over the free space");
    }
    // what this pass (or the check that skipped it) left free: whatever is freed above it until the next pass is what the next
    // pass covers — the free bytes below it hold nothing but the pass's own random data
    note_free(letter, rf_win::shred::free_space(root)?.free_bytes);
    Ok(())
}

/// The Settings › Advanced card: the switch that makes and removes the task. The task is written right away, on a background
/// thread (the elevated schtasks waits for the user's answer); a task that could not be made (the prompt declined) puts the
/// switch back and says why under the card.
pub fn card(p: &Palette, s: &Settings, cx: &mut App) -> AnyElement {
    let on = s.wipe_free_space;
    let minutes = s.wipe_idle_minutes;
    let set_letters = s.wipe_letters.clone();
    let mut desc = tx(
        "Yalnızca prize takılıyken, {n} dakika hareketsizlikten sonra. SSD'de Windows boş hücreleri siler (TRIM); sabit diskte boş alan rastgele veriyle örtülür. 10 GB her zaman boş kalır. Yönetici hakları bir kez istenir.",
        "On mains power only, after {n} minutes without activity. On an SSD Windows erases the freed cells (TRIM); on a hard disk the free space is covered with random data. 10 GB always stays free. Administrator rights are asked for once.",
    )
    .replace("{n}", &minutes.to_string());
    if let Some(m) = &wipe_state(cx).message {
        desc.push('\n');
        desc.push_str(m);
    }
    crate::settings_view::card(
        p,
        L::Flame,
        tx("Bilgisayar boşta kalınca boş alanı temizle", "Clean the free space while the PC is idle"),
        Some(&desc),
        crate::settings_view::switch("wipe-free-space", p, on, move |_, cx| {
            // the setting first, the task behind it (the task is what does the work); one that could not be made puts the
            // switch back where it was
            let to = !on;
            crate::settings::update(cx, |s| s.wipe_free_space = to);
            wipe_state(cx).message = None;
            let set_letters = set_letters.clone();
            cx.spawn(async move |cx| {
                let got = cx.background_spawn(async move { schedule(to, &letters_of(&set_letters), minutes) }).await;
                let _ = cx.update(|cx| {
                    if let Err(e) = got {
                        crate::settings::update(cx, |s| s.wipe_free_space = !to);
                        wipe_state(cx).message = Some(format!("{} {e:#}", tx("Görev değiştirilemedi:", "The task could not be changed:")));
                    }
                    cx.refresh_windows();
                });
            })
            .detach();
        }),
    )
}

/// The letters the task cleans: the setting's own, or every fixed local disk when the setting is empty. Asked for at the flip
/// of the switch (the disk list is read then, never while the page draws).
fn letters_of(setting: &[String]) -> Vec<char> {
    let set: Vec<char> = setting.iter().filter_map(|s| s.chars().next()).filter(|c| c.is_ascii_alphabetic()).collect();
    if !set.is_empty() {
        return set;
    }
    rf_win::drives::list_drives()
        .iter()
        .filter(|d| d.kind == rf_win::drives::DriveKind::Fixed)
        .map(|d| d.letter)
        .collect()
}

/// What the card says under itself: the outcome of the last flip of its switch, until the next one.
#[derive(Default)]
struct WipeState {
    message: Option<String>,
}

impl Global for WipeState {}

fn wipe_state(cx: &mut App) -> &mut WipeState {
    if !cx.has_global::<WipeState>() {
        cx.set_global(WipeState::default());
    }
    cx.global_mut::<WipeState>()
}

#[cfg(test)]
mod tests {
    use super::task_xml;
    use std::path::Path;

    /// The task's XML: the settings the pass depends on are all in it, one action per letter.
    #[test]
    fn the_task_xml_has_the_idle_settings_and_one_action_per_letter() {
        let xml = task_xml(Path::new(r"C:\Program Files\rustyfiles\rustyfiles.exe"), &['C', 'D'], 5);
        assert!(xml.contains("DisallowStartIfOnBatteries"), "never on battery");
        assert!(xml.contains("StopOnIdleEnd"), "ends when the idleness does");
        assert!(xml.contains("PT5M"), "the idle time is the setting's");
        assert!(xml.contains("HighestAvailable"), "TRIM needs the administrator");
        assert_eq!(xml.matches("<Exec>").count(), 2, "one action per letter");
        assert!(xml.contains("--wipe-free-space=C</Arguments>"));
        assert!(xml.contains("--wipe-free-space=D</Arguments>"));
        assert!(xml.contains(r"C:\Program Files\rustyfiles\rustyfiles.exe</Command>"), "the exe itself runs");
    }

    #[test]
    fn the_xml_escapes_and_the_letters_fill_the_actions() {
        let xml = task_xml(Path::new(r"C:\A & B\ rustyfiles.exe"), &['E'], 30);
        assert!(xml.contains("C:\\A &amp; B\\ rustyfiles.exe</Command>"), "an exe with & and spaces");
        assert!(xml.contains("PT30M"));
        assert_eq!(xml.matches("<Exec>").count(), 1);
        assert!(xml.contains("--wipe-free-space=E</Arguments>"));
    }
}
