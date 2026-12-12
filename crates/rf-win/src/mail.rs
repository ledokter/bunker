//! "Send by e-mail" in the Share menu: a new message in the default mail program, the files attached (Simple MAPI's
//! `MAPISendMailW`, what Explorer's old "Send to > Mail recipient" used). The mail program shows its own window; nothing is sent
//! until the user sends it there.
//!
//! WHY: the Share button opened Windows' share sheet, which on some PCs stays an empty frosted window and freezes the app; the
//! Share menu of our own offers what is asked for most (mail, Ferry, the user's own programs) without it.

use std::path::PathBuf;

use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Mapi::{LPMAPISENDMAILW, MAPI_DIALOG, MAPI_LOGON_UI, MapiFileDescW, MapiMessageW};
use windows::core::{PWSTR, s, w};

use crate::wide::wide;

/// Simple MAPI's answer when the user closes the message without sending it.
const MAPI_USER_ABORT: u32 = 1;

/// Opens a new message with `paths` attached in the default mail program. Blocks until the program has taken the message (some
/// keep the call until their window closes): call it on a thread of its own, never on a window's thread.
pub fn send_files(paths: &[PathBuf], subject: &str) -> anyhow::Result<()> {
    anyhow::ensure!(!paths.is_empty(), "nothing to attach");
    // (the strings live until the call returns: MAPI reads them in place)
    let mut names: Vec<Vec<u16>> = paths.iter().map(wide).collect();
    let mut titles: Vec<Vec<u16>> = paths.iter().map(|p| wide(p.file_name().unwrap_or(p.as_os_str()))).collect();
    let mut subject = wide(subject);
    let mut files: Vec<MapiFileDescW> = names
        .iter_mut()
        .zip(titles.iter_mut())
        .map(|(n, t)| MapiFileDescW { nPosition: u32::MAX, lpszPathName: PWSTR(n.as_mut_ptr()), lpszFileName: PWSTR(t.as_mut_ptr()), ..Default::default() })
        .collect();
    let message = MapiMessageW { lpszSubject: PWSTR(subject.as_mut_ptr()), nFileCount: files.len() as u32, lpFiles: files.as_mut_ptr(), ..Default::default() };
    // (MAPI32.dll is Windows' stub that hands the call to the default mail program; the crate has the function's type only)
    let send: LPMAPISENDMAILW = unsafe {
        let dll = LoadLibraryW(w!("MAPI32.dll"))?;
        GetProcAddress(dll, s!("MAPISendMailW")).map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(usize, usize, *const MapiMessageW, u32, u32) -> u32>(f))
    };
    let send = send.ok_or_else(|| anyhow::anyhow!("MAPI32.dll has no MAPISendMailW"))?;
    let code = unsafe { send(0, 0, &message, MAPI_DIALOG | MAPI_LOGON_UI, 0) };
    match code {
        0 | MAPI_USER_ABORT => Ok(()),
        // 2 (MAPI_E_FAILURE) and 3 (MAPI_E_LOGIN_FAILURE) are what Windows answers with no mail program that takes Simple MAPI
        c => anyhow::bail!("MAPISendMailW: {c} (no mail program set up for sending files?)"),
    }
}
