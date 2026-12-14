//! VeraCrypt from the right-click menu: "Mount with VeraCrypt…" on a container, "Dismount" on a mounted volume's drive,
//! "New VeraCrypt container…". VeraCrypt itself does the work (its encryption is audited and is not redone here); BUNKER
//! starts it with its documented command line.
//!
//! The password is never passed on the command line (other programs can read a process's command line): VeraCrypt asks for
//! it in its own window, as it does when used by itself. `/quit` makes it act and exit without showing its main window.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail};

/// `VeraCrypt.exe`, where it is installed (the usual place, then the place its setup recorded); None when it is not.
pub fn exe() -> Option<PathBuf> {
    folder().map(|d| d.join("VeraCrypt.exe")).filter(|p| p.is_file())
}

/// `VeraCrypt Format.exe`, the wizard that makes containers.
pub fn format_exe() -> Option<PathBuf> {
    folder().map(|d| d.join("VeraCrypt Format.exe")).filter(|p| p.is_file())
}

fn folder() -> Option<PathBuf> {
    for var in ["ProgramW6432", "ProgramFiles"] {
        if let Some(pf) = std::env::var_os(var) {
            let d = PathBuf::from(pf).join("VeraCrypt");
            if d.join("VeraCrypt.exe").is_file() {
                return Some(d);
            }
        }
    }
    // its setup records the program in Windows' list of installed programs
    let key = windows_registry::LOCAL_MACHINE.open(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\VeraCrypt").ok()?;
    let icon = key.get_string("DisplayIcon").ok()?;
    let exe = PathBuf::from(icon.trim_matches('"').split(',').next()?.trim_matches('"'));
    exe.parent().map(Path::to_path_buf)
}

/// Whether a file looks like a VeraCrypt (or TrueCrypt) container by its name. A container has no signature (it is random
/// bytes from its first byte), so its name is all there is to go by; any file can still be mounted from Shift's menu.
pub fn is_container_name(path: &Path) -> bool {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    matches!(ext.as_str(), "hc" | "tc")
}

/// Whether drive `letter` is a mounted VeraCrypt volume (its kernel device is VeraCrypt's own).
pub fn is_mounted_volume(letter: char) -> bool {
    use windows::Win32::Storage::FileSystem::QueryDosDeviceW;
    let name = crate::wide::wide(format!("{}:", letter.to_ascii_uppercase()));
    let mut buf = [0u16; 512];
    // SAFETY: the name is a NUL-ended string that lives through the call; the buffer's length is its own
    let n = unsafe { QueryDosDeviceW(windows::core::PCWSTR(name.as_ptr()), Some(&mut buf)) } as usize;
    n > 0 && crate::wide::from_wide(&buf).starts_with(r"\Device\VeraCryptVolume")
}

/// The drive letter of `path` when it is a drive's root (`X:\`).
pub fn root_letter(path: &Path) -> Option<char> {
    let s = path.to_string_lossy();
    let b = s.as_bytes();
    (matches!(b.len(), 2 | 3) && b[0].is_ascii_alphabetic() && b[1] == b':' && (b.len() == 2 || b[2] == b'\\' || b[2] == b'/'))
        .then(|| (b[0] as char).to_ascii_uppercase())
}

/// The last free drive letter from Z: down to D: (VeraCrypt's own habit is to take from the end too).
pub fn free_letter() -> Option<char> {
    // SAFETY: no arguments; returns a bitmask of the letters in use
    let used = unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() };
    (b'D'..=b'Z').rev().map(|c| c as char).find(|c| used & (1 << (*c as u8 - b'A')) == 0)
}

/// Mounts `container` on `letter`: VeraCrypt asks for the password in its own window, mounts, and exits. Blocks until it
/// exits (call it off the interface's thread). Ok when the drive is there afterwards.
pub fn mount(container: &Path, letter: char) -> Result<()> {
    let Some(exe) = exe() else { bail!(NotInstalled) };
    let status = Command::new(exe)
        .arg("/volume")
        .arg(container)
        .args(["/letter", &letter.to_string(), "/quit"])
        .status()?;
    if !is_mounted_volume(letter) {
        bail!(NotMounted(status.code().unwrap_or(-1)));
    }
    Ok(())
}

/// Dismounts drive `letter` (refused by VeraCrypt while a program holds a file open on it; never forced).
pub fn dismount(letter: char) -> Result<()> {
    let Some(exe) = exe() else { bail!(NotInstalled) };
    Command::new(exe).args(["/dismount", &letter.to_string(), "/quit", "/silent"]).status()?;
    if is_mounted_volume(letter) {
        bail!(StillMounted);
    }
    Ok(())
}

/// Opens VeraCrypt's wizard that makes a new container (or encrypts a drive): its steps are its own.
pub fn new_container() -> Result<()> {
    let Some(exe) = format_exe() else { bail!(NotInstalled) };
    Command::new(exe).spawn()?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
#[error("VeraCrypt is not installed")]
pub struct NotInstalled;

#[derive(Debug, thiserror::Error)]
#[error("the volume was not mounted (wrong password, cancelled, or not a VeraCrypt container; VeraCrypt's code {0})")]
pub struct NotMounted(pub i32);

#[derive(Debug, thiserror::Error)]
#[error("the volume is still mounted: a program has a file open on it")]
pub struct StillMounted;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_and_names() {
        assert_eq!(root_letter(Path::new(r"x:\")), Some('X'));
        assert_eq!(root_letter(Path::new("Q:")), Some('Q'));
        assert_eq!(root_letter(Path::new(r"C:\Windows")), None);
        assert!(is_container_name(Path::new(r"D:\coffre.HC")));
        assert!(!is_container_name(Path::new(r"D:\coffre.zip")));
        // the system drive is never VeraCrypt's own device here
        assert!(!is_mounted_volume('C'));
    }
}
