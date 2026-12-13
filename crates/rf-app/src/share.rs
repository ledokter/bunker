//! The Share buttons (the file list's menu and toolbar, the sidebar's menu, DirectLook): a Share menu of our own.
//!
//! WHY NOT WINDOWS' SHARE SHEET ANY MORE: the sheet (`rf_win::share`, issue 48) stayed an empty frosted window on some PCs and froze
//! the app with it, and what it offers cannot be changed. The menu offers what is asked for most: a new e-mail with the files
//! attached, copying the files or their paths, Ferry to the network's other devices, and the user's own programs, which they add,
//! change and remove in Settings > Appearance like the toolbar's commands (`crate::quick_commands::CommandList::Share`).

use std::path::PathBuf;

use gpui_kit::assets::IconName as L;
use gpui_kit::*;

use crate::fluent_menu::{Item, Menu, MenuIcon};
use crate::i18n::tx;
use crate::t;

/// Opens the Share menu for `paths` at the pointer, in `window`.
pub fn open(paths: Vec<PathBuf>, window: &mut Window, cx: &mut App) {
    if paths.is_empty() {
        return;
    }
    // (after the click that asked for it is handled: the button may sit in a menu that is closing)
    window.defer(cx, move |window, cx| {
        let items = items(&paths, cx);
        crate::fluent_menu::show(Menu { quick: Vec::new(), items }, window.mouse_position(), window, cx);
    });
}

fn items(paths: &[PathBuf], cx: &App) -> Vec<Item> {
    let mut v = Vec::new();
    {
        let paths = paths.to_vec();
        v.push(Item::action(tx("E-posta ile gönder", "Send by e-mail"), MenuIcon::Lucide(L::Mail), move |window, cx| mail(paths.clone(), window, cx)));
    }
    {
        let paths = paths.to_vec();
        v.push(Item::action(tx("Dosyaları kopyala", "Copy the files"), MenuIcon::Lucide(L::Copy), move |_, _| {
            let paths = paths.clone();
            rf_win::sta::run(move |owner| {
                if let Err(e) = rf_win::clipboard::set_files(owner, &paths, rf_win::fileops::Transfer::Copy) {
                    log::warn!("share: clipboard: {e:#}");
                }
            });
        }));
    }
    {
        let text = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\r\n");
        let label = if paths.len() > 1 { tx("Yolları kopyala", "Copy the paths") } else { tx("Yolu kopyala", "Copy the path") };
        v.push(Item::action(label, MenuIcon::Lucide(L::Link), move |_, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))));
    }
    v.push(Item::sub(t!("Ferry ile gönder"), MenuIcon::Lucide(L::Send), crate::ferry::menu_items(paths, cx)));
    let own = cx.global::<crate::settings::Settings>().share_targets.clone();
    if !own.is_empty() {
        v.push(Item::Separator);
        let folder = paths.first().and_then(|p| p.parent()).map(|p| p.to_path_buf());
        for command in own {
            let (paths, folder) = (paths.to_vec(), folder.clone());
            let label = command.menu_label().to_string();
            v.push(Item::action(label, MenuIcon::Lucide(L::AppWindow), move |window, cx| {
                crate::quick_commands::run(command.clone(), folder.clone(), paths.clone(), window, cx)
            }));
        }
    }
    v.push(Item::Separator);
    v.push(Item::action(tx("Paylaş menüsünü düzenle…", "Edit the Share menu…"), MenuIcon::Lucide(L::Settings), |_, cx| {
        open_share_settings(cx)
    }));
    v
}

/// Settings > Appearance, where the Share menu's apps are edited. `show_settings` alone only brings forward a Settings tab that is
/// already open: without one the item did nothing (the user, 2026-12-13: "la feuille de partage editable ne marche pas"), and in
/// DirectLook, a process of its own, there is no workspace at all. A second launch with `--settings=` opens the page in the running
/// app either way, as the Dock does.
fn open_share_settings(cx: &mut App) {
    crate::settings_view::open_page(crate::settings_view::Page::Appearance, cx);
    if crate::workspace::show_settings(cx) {
        return;
    }
    let Ok(me) = std::env::current_exe() else { return };
    let main = if me.file_stem().is_some_and(|s| s.eq_ignore_ascii_case("directlook")) { me.with_file_name("rustyfiles.exe") } else { me };
    std::thread::spawn(move || {
        if let Err(e) = std::process::Command::new(&main).arg("--settings=appearance").spawn() {
            log::warn!("share: cannot open the settings with {}: {e}", main.display());
        }
    });
}

/// A new message in the default mail program with `paths` attached, on a thread of its own (the program may hold the call while
/// its window is open). Nothing set up for it: said in a dialog, not left silent.
fn mail(paths: Vec<PathBuf>, window: &mut Window, cx: &mut App) {
    let subject = match paths.as_slice() {
        [one] => one.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        many => format!("{} {}", many.len(), t!("öğe")),
    };
    let window = window.window_handle();
    let (send, result) = futures::channel::oneshot::channel();
    let _ = std::thread::Builder::new().name("share mail".into()).spawn(move || {
        let _ = send.send(rf_win::mail::send_files(&paths, &subject));
    });
    cx.spawn(async move |cx| {
        if let Ok(Err(e)) = result.await {
            log::warn!("share: mail: {e:#}");
            let e = anyhow::anyhow!("{}", tx(
                "E-posta programı açılamadı. Windows ayarlarında varsayılan bir e-posta uygulaması seçin.",
                "The mail program could not be opened. Choose a default mail app in Windows' settings.",
            ));
            let _ = window.update(cx, |_, window, cx| crate::program_launch::launch_error(e, window, cx));
        }
    })
    .detach();
}
