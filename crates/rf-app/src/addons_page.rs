//! Settings > Eklentiler: the add-ons rustyfiles can install (`addons.rs`), each with its version, licence and source, and Install,
//! Update and Remove. The list is read when the page is first shown (and with "Yeniden dene" after a failure); an install runs on a
//! thread of its own and says how far it is.
//!
//! UPDATES (the user, 2026-12-08: "addons'larda otomatik güncelleme, güncelleme denetleme"). The list is also read in the background,
//! half a minute after the start and then every six hours ([`start_checks`]). A newer version of an installed add-on is shown in the
//! status bar, where one click updates it; with "Eklentileri kendiliğinden güncelle" (off by default) it is installed by itself.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use gpui_kit::assets::IconName as L;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::addons::{self, AddonInfo, Manifest};
use crate::settings_view::{button, card, section};
use crate::t;
use crate::theme::Palette;

/// An install or update under way: the bytes so far and in all, and its cancel switch.
struct Busy {
    done: Arc<AtomicU64>,
    total: u64,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
struct State {
    manifest: Option<Result<Manifest, String>>,
    loading: bool,
    busy: HashMap<String, Busy>,
    /// The last thing that went wrong with an add-on (shown under it until the next try).
    errors: HashMap<String, String>,
}

impl Global for State {}

fn state(cx: &mut App) -> &mut State {
    if !cx.has_global::<State>() {
        cx.set_global(State::default());
    }
    cx.global_mut::<State>()
}

fn load(cx: &mut App) {
    let st = state(cx);
    if st.loading {
        return;
    }
    st.loading = true;
    cx.spawn(async move |cx| {
        let got = cx.background_spawn(async { addons::fetch_manifest() }).await;
        cx.update(|cx| {
            let st = cx.global_mut::<State>();
            st.loading = false;
            st.manifest = Some(got);
            cx.refresh_windows();
        });
    })
    .detach();
}

/// What the add-on is for, in the user's language (the list's own words are English).
fn description(id: &str) -> Option<&'static str> {
    match id {
        "hypertask" => Some(t!("Görev yöneticisi: çalışan işlemler, hizmetler ve işlemci, bellek, disk, ağ ve ekran kartı kullanımı")),
        _ => None,
    }
}

/// The installed add-ons the list has a newer version of, for this processor.
fn updates_in(m: &Manifest) -> Vec<AddonInfo> {
    m.addons
        .iter()
        .filter(|i| i.file().is_some() && addons::installed(&i.id).is_some_and(|h| addons::newer(&i.version, &h.version)))
        .cloned()
        .collect()
}

/// The updates the last background check found, until they are installed (the status bar offers them).
static WAITING: std::sync::Mutex<Vec<AddonInfo>> = std::sync::Mutex::new(Vec::new());

/// The first add-on update waiting, as "HyperTask 1.2.0", for the status bar.
pub fn update_waiting() -> Option<String> {
    WAITING.lock().ok()?.first().map(|i| format!("{} {}", i.name, i.version))
}

/// Starts the background checks for add-on updates. (A test copy with its own `RUSTYFILES_CONFIG_DIR` has its own add-ons there,
/// so it checks and updates only those; `RUSTYFILES_ADDONS_MANIFEST` gives it a list of its own.)
pub fn start_checks(cx: &mut App) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(std::time::Duration::from_secs(30)).await;
        loop {
            if let Ok(m) = cx.background_spawn(async { addons::fetch_manifest() }).await {
                let ups = updates_in(&m);
                let auto = cx.update(|cx| {
                    // the page shows what was read now (and its Update button)
                    state(cx).manifest = Some(Ok(m));
                    cx.global::<crate::settings::Settings>().addons_auto_update
                });
                *WAITING.lock().unwrap() = ups.clone();
                let _ = cx.update(|cx| cx.refresh_windows());
                if auto {
                    for info in ups {
                        let _ = cx.update(|cx| update_now(info, cx));
                    }
                }
            }
            cx.background_executor().timer(std::time::Duration::from_secs(6 * 60 * 60)).await;
        }
    })
    .detach();
}

/// The status bar's click: every waiting update is installed.
pub fn update_waiting_now(cx: &mut App) {
    let list = WAITING.lock().map(|w| w.clone()).unwrap_or_default();
    for info in list {
        update_now(info, cx);
    }
}

/// Updates one add-on with a card in the Status Center that shows the download.
fn update_now(info: AddonInfo, cx: &mut App) {
    if state(cx).busy.contains_key(&info.id) {
        return;
    }
    let title = format!("{} {} {}", t!("Eklenti güncelleniyor:"), info.name, info.version);
    let id = info.id.clone();
    let on_done: crate::status_center::OnDone = Box::new(move |ok, cx: &mut App| {
        if ok {
            if let Ok(mut w) = WAITING.lock() {
                w.retain(|i| i.id != id);
            }
        }
        cx.refresh_windows();
    });
    crate::status_center::start_with_id(
        cx,
        title,
        move |t| {
            let progress = |done: u64, total: u64| (t.on_progress)((total / 1024) as u32, (done / 1024) as u32, None);
            addons::install(&info, &progress, &|| t.cancel.load(Ordering::Relaxed)).map(|_| true).map_err(|e| anyhow::anyhow!(e))
        },
        Some(on_done),
    );
}

fn install(info: AddonInfo, cx: &mut App) {
    let id = info.id.clone();
    let done = Arc::new(AtomicU64::new(0));
    let cancel = Arc::new(AtomicBool::new(false));
    let total = info.file().map_or(0, |f| f.size);
    let st = state(cx);
    st.errors.remove(&id);
    st.busy.insert(id.clone(), Busy { done: done.clone(), total, cancel: cancel.clone() });
    // the page shows the progress: it is drawn again now and then while the install runs
    cx.spawn({
        let id = id.clone();
        async move |cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(250)).await;
                let going = cx.update(|cx| {
                    cx.refresh_windows();
                    cx.try_global::<State>().is_some_and(|s| s.busy.contains_key(&id))
                });
                if !going {
                    break;
                }
            }
        }
    })
    .detach();
    cx.spawn(async move |cx| {
        let (d, c) = (done.clone(), cancel.clone());
        let installed_id = info.id.clone();
        let got = cx
            .background_spawn(async move { addons::install(&info, &|n, _| d.store(n, Ordering::Relaxed), &|| c.load(Ordering::Relaxed)).map(|_| ()) })
            .await;
        cx.update(|cx| {
            if got.is_ok() {
                if let Ok(mut w) = WAITING.lock() {
                    w.retain(|i| i.id != installed_id);
                }
            }
            let st = cx.global_mut::<State>();
            st.busy.remove(&id);
            if let Err(e) = got {
                st.errors.insert(id, e);
            }
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Removes an add-on: its running program is ended first, off the interface thread.
///
/// WHY (discussions 825 and 827: "clicking the Remove button did nothing ... I had to manually open Task Manager, locate the process,
/// and end the task before I could remove it"). An add-on keeps running in the background, and Windows does not delete a program
/// that is running, so the folder stayed and the button only showed an error under the card. Whatever still runs from its folder
/// a moment later is ended.
fn remove(id: String, cx: &mut App) {
    let task = cx.background_spawn({
        let id = id.clone();
        async move {
            if let Some(dir) = addons::dir_of(&id) {
                let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
                while std::time::Instant::now() < until && !rf_win::folder_procs::running_in(&dir).is_empty() {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                rf_win::folder_procs::end_in(&dir, std::time::Duration::from_secs(3));
            }
            addons::remove(&id)
        }
    });
    cx.spawn(async move |cx| {
        let got = task.await;
        let _ = cx.update(|cx| {
            let st = state(cx);
            match got {
                Ok(()) => {
                    st.errors.remove(&id);
                }
                Err(e) => {
                    st.errors.insert(id, format!("{}: {e}", t!("Kaldırılamadı (program açık olabilir)")));
                }
            }
            cx.refresh_windows();
        });
    })
    .detach();
}

fn open_url(url: String) {
    std::thread::spawn(move || {
        let _ = rf_win::shell::open(std::path::Path::new(&url));
    });
}

pub fn page(p: &Palette, cx: &mut App) -> Vec<AnyElement> {
    if state(cx).manifest.is_none() {
        load(cx);
    }
    let mut out: Vec<AnyElement> = vec![
        div()
            .text_sm()
            .text_color(p.text_secondary)
            .child(t!("Eklentiler rustyfiles'a ayrı programlar olarak eklenir: yalnızca siz kurunca indirilir, rustyfiles'ın listesindeki parmak iziyle (SHA-256) denetlenir ve istediğiniz zaman kaldırılır."))
            .into_any_element(),
    ];
    let st = state(cx);
    let manifest = match &st.manifest {
        None => {
            out.push(div().pt_3().text_sm().text_color(p.text_secondary).child(t!("Eklenti listesi okunuyor…")).into_any_element());
            return out;
        }
        Some(Err(e)) => {
            let e = e.clone();
            out.push(card(p, L::CircleAlert, t!("Eklenti listesi okunamadı"), Some(&e), button("addons-retry", p, t!("Yeniden dene"), |_, cx| {
                state(cx).manifest = None;
                load(cx);
            })));
            return out;
        }
        Some(Ok(m)) => m.clone(),
    };
    let auto = cx.global::<crate::settings::Settings>().addons_auto_update;
    out.push(card(
        p,
        L::RefreshCw,
        t!("Eklentileri kendiliğinden güncelle"),
        Some(t!("Yeni sürüm çıkınca kendiliğinden kurulur. Kapalıyken yeni sürüm durum çubuğunda haber verilir.")),
        crate::settings_view::switch("addons-auto-update", p, auto, move |_, cx| crate::settings::update(cx, |s| s.addons_auto_update = !auto)),
    ));
    out.push(section(p, t!("Kullanılabilir")));
    if manifest.addons.is_empty() {
        out.push(div().text_sm().text_color(p.text_secondary).child(t!("Şu an kurulabilecek bir eklenti yok.")).into_any_element());
    }
    for info in manifest.addons {
        let id = info.id.clone();
        let have = addons::installed(&id);
        let busy = state(cx).busy.get(&id).map(|b| (b.done.load(Ordering::Relaxed), b.total, b.cancel.clone()));
        let error = state(cx).errors.get(&id).cloned();
        let available = info.file().is_some();
        let mut facts = Vec::new();
        match &have {
            Some(h) => facts.push(format!("{} {}", t!("Kurulu:"), h.version)),
            None => facts.push(format!("{} {}", t!("Sürüm:"), info.version)),
        }
        if let Some(h) = &have
            && addons::newer(&info.version, &h.version)
        {
            facts.push(format!("{} {}", t!("Yeni sürüm:"), info.version));
        }
        facts.push(info.license.clone());
        if let Some(f) = info.file().filter(|f| f.size > 0) {
            facts.push(format!("{:.1} MB", f.size as f64 / 1e6));
        }
        let mut desc = description(&id).map(str::to_string).unwrap_or_default();
        if !desc.is_empty() {
            desc.push('\n');
        }
        desc.push_str(&facts.join(" · "));
        if let Some(e) = &error {
            desc.push('\n');
            desc.push_str(e);
        }
        if !available {
            desc.push('\n');
            desc.push_str(t!("Bu işlemci için henüz bir sürümü yok."));
        }
        let control: AnyElement = match (busy, &have) {
            (Some((done, total, cancel)), _) => {
                let text = if total > 0 { format!("{} {}%", t!("İndiriliyor"), (done * 100 / total.max(1)).min(100)) } else { format!("{} {:.1} MB", t!("İndiriliyor"), done as f64 / 1e6) };
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_sm().text_color(p.text_secondary).child(text))
                    .child(button(SharedString::from(format!("addon-cancel-{id}")), p, t!("İptal"), move |_, _| cancel.store(true, Ordering::Relaxed)))
                    .into_any_element()
            }
            (None, Some(h)) => {
                let mut row = h_flex().gap_2();
                // a program of its own (HyperTask): opened from here. It had no other way in (Discord, 2026-12-10: "I don't even know how
                // to start it").
                if let Some(exe) = addons::program(&id)
                {
                    row = row.child(button(SharedString::from(format!("addon-open-{id}")), p, t!("Aç"), move |_, cx| {
                        // (the add-on takes rustyfiles' theme and language for its first frame: HyperTask's README)
                        let s = cx.global::<crate::settings::Settings>();
                        let theme = match s.theme {
                            crate::settings::ThemePref::System => "system",
                            crate::settings::ThemePref::Light => "light",
                            crate::settings::ThemePref::Dark => "dark",
                            crate::settings::ThemePref::Black => "black",
                        };
                        let args = ["--theme".to_string(), theme.to_string(), "--lang".to_string(), s.language.code().to_string()];
                        let exe = exe.clone();
                        std::thread::spawn(move || {
                            if let Err(e) = std::process::Command::new(&exe).args(&args).spawn() {
                                log::warn!("add-on: could not start {}: {e}", exe.display());
                            }
                        });
                    }));
                }
                if available && addons::newer(&info.version, &h.version) {
                    let i = info.clone();
                    row = row.child(button(SharedString::from(format!("addon-update-{id}")), p, t!("Güncelle"), move |_, cx| install(i.clone(), cx)));
                }
                let rid = id.clone();
                row.child(button(SharedString::from(format!("addon-remove-{id}")), p, t!("Kaldır"), move |_, cx| remove(rid.clone(), cx))).into_any_element()
            }
            (None, None) if available => {
                let i = info.clone();
                button(SharedString::from(format!("addon-install-{id}")), p, t!("Kur"), move |_, cx| install(i.clone(), cx))
            }
            (None, None) => div().into_any_element(),
        };
        out.push(card(p, L::Download, &info.name, Some(&desc), control));
        let source = info.source.clone();
        if !source.is_empty() {
            out.push(
                div()
                    .id(SharedString::from(format!("addon-source-{id}")))
                    .pl_4()
                    .pt_1()
                    .text_xs()
                    .text_color(p.accent)
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(format!("{} {}", t!("Kaynak kodu:"), source))
                    .on_click(move |_, _, _| open_url(source.clone()))
                    .into_any_element(),
            );
        }
    }
    let _ = v_flex;
    out
}

