//! The guard's only UI: one message box, in English.
//! NOT RUN by the author of this crate (it opens a window).

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MessageBoxW};
use windows::core::PCWSTR;

use super::wide;
use crate::machine::Message;
use crate::messages;
use crate::sys::Ui;

pub struct RealUi;

impl Ui for RealUi {
    fn message(&mut self, m: Message) {
        let body = messages::body(m);
        if body.is_empty() {
            return;
        }
        let (text, title) = (wide(&body), wide(messages::TITLE));
        // SAFETY: both strings are NUL-terminated. Blocks until the user closes it.
        unsafe {
            MessageBoxW(None, PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), MB_OK | MB_ICONWARNING | MB_SETFOREGROUND);
        }
    }
}
