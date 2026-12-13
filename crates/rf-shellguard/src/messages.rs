//! The words of the guard's one message box. The guard has no UI toolkit and does not link the app,
//! so it carries its own English text instead of the app's `t!` keys.

use crate::machine::Message;

/// The offline repair line (plan 6.3, route 4).
pub const REPAIR_LINE: &str = r#"reg delete "HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon" /v Shell /f"#;

pub const TITLE: &str = "BUNKER";

pub fn body(m: Message) -> String {
    let value = format!(
        "BUNKER could not remove its Shell setting, so the next sign-in would start it again. To switch it off, open a command prompt and run:\n\n{REPAIR_LINE}\n\nthen sign out."
    );
    let explorer = "Explorer did not start. Press Ctrl+Shift+Esc, choose Run new task and run explorer.exe.";
    match (m.value_left, m.explorer_down) {
        (true, true) => format!("{explorer}\n\n{value}"),
        (true, false) => value,
        (false, true) => explorer.to_string(),
        (false, false) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_repair_line_is_in_every_text_that_leaves_the_value_set() {
        for down in [false, true] {
            let t = body(Message { value_left: true, explorer_down: down });
            assert!(t.contains(REPAIR_LINE), "{down}");
        }
        let only_explorer = body(Message { value_left: false, explorer_down: true });
        assert!(!only_explorer.contains("reg delete") && only_explorer.contains("explorer.exe"));
    }

    #[test]
    fn nothing_is_empty_when_a_box_is_shown() {
        assert!(body(Message { value_left: false, explorer_down: false }).is_empty());
        assert!(!body(Message { value_left: true, explorer_down: true }).is_empty());
    }

    #[test]
    fn the_repair_line_is_what_the_plan_prints() {
        assert_eq!(REPAIR_LINE, "reg delete \"HKCU\\Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon\" /v Shell /f");
    }
}
