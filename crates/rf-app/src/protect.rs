//! The right-click menu's "Protect" submenu: encrypt and decrypt in the OpenPGP format (GnuPG's), hide a file in a picture
//! and find it again, mount and dismount VeraCrypt volumes. The work is rf_win's (openpgp.rs, stego.rs, veracrypt.rs) and
//! runs in the Status Center; here are the questions asked first.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::*;

use crate::folder_view::FolderView;
use crate::prompt::{Button, Kind};
use crate::t;

/// The shortest password accepted for what BUNKER encrypts itself (a picture's hidden file, an OpenPGP file).
const MIN_PASSWORD: usize = 8;

/// A new password, asked twice (the second time catches a typing mistake), then given to `then`.
fn ask_new_password(title: SharedString, message: String, then: Rc<dyn Fn(String, &mut Window, &mut App)>, window: &mut Window, cx: &mut App) {
    let again_title = title.clone();
    crate::prompt::show_secret(
        title,
        Some(message),
        t!("Password (8 characters or more)").to_string(),
        vec![
            Button::new(t!("Next"), Kind::Primary, move |pw, window, cx| {
                let pw = pw.unwrap_or_default();
                if pw.chars().count() < MIN_PASSWORD {
                    return Err(t!("The password needs 8 characters or more.").to_string());
                }
                let (then, title) = (then.clone(), again_title.clone());
                window.defer(cx, move |window, cx| {
                    crate::prompt::show_secret(
                        title,
                        Some(t!("Type the password again. Without it nothing can be opened: keep it safe.").to_string()),
                        t!("Password").to_string(),
                        vec![
                            Button::new(t!("OK"), Kind::Primary, move |again, window, cx| {
                                if again.as_deref() != Some(pw.as_str()) {
                                    return Err(t!("The two passwords differ.").to_string());
                                }
                                then(pw.clone(), window, cx);
                                Ok(())
                            }),
                            Button::cancel(),
                        ],
                        window,
                        cx,
                    );
                });
                Ok(())
            }),
            Button::cancel(),
        ],
        window,
        cx,
    );
}

/// A password asked once (to open what was encrypted), then given to `then`.
fn ask_password(title: SharedString, message: String, then: impl Fn(String, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    crate::prompt::show_secret(
        title,
        Some(message),
        t!("Password").to_string(),
        vec![
            Button::new(t!("OK"), Kind::Primary, move |pw, _, cx| {
                let pw = pw.unwrap_or_default();
                if pw.is_empty() {
                    return Err(t!("Type the password.").to_string());
                }
                then(pw, cx);
                Ok(())
            }),
            Button::cancel(),
        ],
        window,
        cx,
    );
}

fn what(paths: &[PathBuf]) -> String {
    if paths.len() == 1 {
        format!("\"{}\"", rf_core::history::display_name(&paths[0]))
    } else {
        crate::i18n::items(paths.len())
    }
}

/// Of a selection of two files, which one is the picture to hide in and which the file to hide: the only picture, or of
/// two pictures the one with more pixels. None when neither is a picture.
pub fn cover_and_secret(items: &[PathBuf]) -> Option<(PathBuf, PathBuf)> {
    let [a, b] = items else { return None };
    if !a.is_file() || !b.is_file() {
        return None;
    }
    let pixels = |p: &Path| rf_win::stego::pixel_count(p);
    match (rf_win::stego::supported(a), rf_win::stego::supported(b)) {
        (true, false) => Some((a.clone(), b.clone())),
        (false, true) => Some((b.clone(), a.clone())),
        (true, true) if pixels(a) >= pixels(b) => Some((a.clone(), b.clone())),
        (true, true) => Some((b.clone(), a.clone())),
        _ => None,
    }
}

impl FolderView {
    /// "Encrypt with a password (OpenPGP)…": the selected files, each into a `.gpg` beside it.
    pub fn encrypt_pgp_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = self.selection_paths().into_iter().filter(|p| p.is_file()).collect();
        if paths.is_empty() {
            return;
        }
        let msg = format!(
            "{} {}",
            what(&paths),
            t!("will be encrypted into .gpg files beside them (OpenPGP, AES-256), which GnuPG and Kleopatra open too. The originals stay: shred them afterwards if they must go.")
        );
        ask_new_password(
            t!("Encrypt with a password").into(),
            msg,
            Rc::new(move |pw, _, cx| crate::status_center::encrypt_pgp(cx, paths.clone(), pw)),
            window,
            cx,
        );
    }

    /// "Decrypt (OpenPGP)…": the selected `.gpg`, `.pgp` and `.asc` files, each beside itself.
    pub fn decrypt_pgp_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = self.selection_paths().into_iter().filter(|p| p.is_file() && rf_win::openpgp::is_encrypted_name(p)).collect();
        if paths.is_empty() {
            return;
        }
        let msg = format!("{} {}", what(&paths), t!("will be decrypted beside the encrypted files."));
        ask_password(t!("Decrypt").into(), msg, move |pw, cx| crate::status_center::decrypt_pgp(cx, paths.clone(), pw), window, cx);
    }

    /// "Hide in a picture…": of the two selected files, the other one hidden in the picture.
    pub fn hide_in_picture_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((cover, secret)) = cover_and_secret(&self.selection_paths()) else { return };
        let room = rf_win::stego::capacity(&cover).unwrap_or(0);
        let msg = t!("\"{file}\" will be hidden in a copy of \"{picture}\", made as a PNG beside it; the two stay as they are. This picture can hide {room}. Send the copy as a file: a messenger or a social network that recompresses pictures destroys what is hidden.")
            .replace("{file}", &rf_core::history::display_name(&secret))
            .replace("{picture}", &rf_core::history::display_name(&cover))
            .replace("{room}", &rf_core::format::size(room));
        ask_new_password(
            t!("Hide in a picture").into(),
            msg,
            Rc::new(move |pw, _, cx| crate::status_center::hide_in_picture(cx, cover.clone(), secret.clone(), pw)),
            window,
            cx,
        );
    }

    /// "Find a hidden file…": what a picture hides, written beside it.
    pub fn reveal_hidden_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = self.selection_paths();
        let [picture] = paths.as_slice() else { return };
        let picture = picture.clone();
        let msg = t!("\"{picture}\": the file hidden in it is written beside it.").replace("{picture}", &rf_core::history::display_name(&picture));
        ask_password(t!("Find a hidden file").into(), msg, move |pw, cx| crate::status_center::reveal_from_picture(cx, picture.clone(), pw), window, cx);
    }

    /// "Mount with VeraCrypt…": VeraCrypt asks for the password itself.
    pub fn veracrypt_mount_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = self.selection_paths();
        let [container] = paths.as_slice() else { return };
        if rf_win::veracrypt::exe().is_none() {
            return not_installed(window, cx);
        }
        if rf_win::veracrypt::free_letter().is_none() {
            return crate::prompt::notice(t!("Mount with VeraCrypt"), t!("No drive letter is free.").to_string(), window, cx);
        }
        crate::status_center::veracrypt_mount(cx, container.clone());
    }

    /// "Dismount (VeraCrypt)" on a mounted volume's drive.
    pub fn veracrypt_dismount(&mut self, letter: char, _: &mut Window, cx: &mut Context<Self>) {
        crate::status_center::veracrypt_dismount(cx, letter);
    }

    /// "New VeraCrypt container…": VeraCrypt's own wizard.
    pub fn veracrypt_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if rf_win::veracrypt::new_container().is_err() {
            not_installed(window, cx);
        }
    }
}

fn not_installed(window: &mut Window, cx: &mut App) {
    crate::prompt::notice(
        t!("VeraCrypt is not installed"),
        t!("VeraCrypt makes and opens encrypted volumes. Install it from veracrypt.fr, or with: winget install IDRIX.VeraCrypt").to_string(),
        window,
        cx,
    );
}
