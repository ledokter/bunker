//! The key filter: turns the key events from the keyboard hook into Quick Look actions.
//! A pure state machine; it does not depend on Windows.

pub const VK_RETURN: u32 = 0x0D;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_LEFT: u32 = 0x25;
pub const VK_UP: u32 = 0x26;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_DOWN: u32 = 0x28;
pub const VK_F5: u32 = 0x74;
pub const VK_F11: u32 = 0x7A;

/// If Space is held this long or longer and let go, the window closes.
pub const HOLD_CLOSE_MS: u64 = 750;
/// For this long after another key, no key makes an action (it must not open while one types).
pub const GUARD_MS: u64 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookKey { Space, Enter, Escape, Up, Down, Left, Right, F5, F11 }

impl LookKey {
    pub fn from_vk(vk: u32) -> Option<LookKey> {
        Some(match vk {
            VK_SPACE => LookKey::Space,
            VK_RETURN => LookKey::Enter,
            VK_ESCAPE => LookKey::Escape,
            VK_UP => LookKey::Up,
            VK_DOWN => LookKey::Down,
            VK_LEFT => LookKey::Left,
            VK_RIGHT => LookKey::Right,
            VK_F5 => LookKey::F5,
            VK_F11 => LookKey::F11,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookAction { Toggle, RunAndClose, Close, Reload, Fullscreen, SelectionMoved }

#[derive(Debug, Default)]
pub struct KeyGate {
    /// The moment of the last invalid key press.
    last_invalid: Option<u64>,
    /// When Space was pressed, while it is down.
    space_down: Option<u64>,
    /// The preview was clicked into while Space was down: the user is using the preview, letting go does not close it (issue 404:
    /// while Space was held a sound or a progress bar was dragged, and when Space was let go the window went away).
    used: bool,
}

impl KeyGate {
    pub fn new() -> KeyGate { KeyGate::default() }

    /// The foreground window changed: the typing protection ends.
    pub fn foreground_changed(&mut self) { self.last_invalid = None; }

    /// Is Space down (to tell repeated presses from a new one).
    pub fn space_held(&self) -> bool { self.space_down.is_some() }

    /// The preview was clicked into: while Space is down its release does not close the window (issue 404).
    pub fn pointer_used(&mut self) {
        if self.space_down.is_some() {
            self.used = true;
        }
    }

    pub fn on_key(&mut self, vk: u32, down: bool, modifiers: bool, now_ms: u64, target_ok: bool) -> Option<LookAction> {
        let Some(key) = LookKey::from_vk(vk) else {
            if down { self.last_invalid = Some(now_ms); }
            return None;
        };
        // Released Space clears the state in every case (also within the guard time), else the next
        // press is taken for automatic repeat and the release makes an action with a stale time.
        let released_at = if key == LookKey::Space && !down { self.space_down.take() } else { None };
        let used = if key == LookKey::Space && !down { std::mem::take(&mut self.used) } else { false };
        if let Some(t) = self.last_invalid {
            if now_ms.saturating_sub(t) < GUARD_MS { return None; }
            self.last_invalid = None;
        }
        if modifiers || !target_ok {
            return None;
        }
        match (key, down) {
            (LookKey::Space, true) => {
                if self.space_down.is_some() { return None; } // otomatik tekrar
                self.space_down = Some(now_ms);
                self.used = false;
                Some(LookAction::Toggle)
            }
            (LookKey::Space, false) => {
                // holding and releasing only closes (if it was held to close an open window,
                // the release must not open it again)
                let held = released_at?;
                (!used && now_ms.saturating_sub(held) >= HOLD_CLOSE_MS).then_some(LookAction::Close)
            }
            (LookKey::Enter, true) => Some(LookAction::RunAndClose),
            (LookKey::Escape, false) => Some(LookAction::Close),
            (LookKey::F5, true) => Some(LookAction::Reload),
            (LookKey::F11, true) => Some(LookAction::Fullscreen),
            (LookKey::Up | LookKey::Down | LookKey::Left | LookKey::Right, false) => Some(LookAction::SelectionMoved),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn space_toggles() { let mut g = KeyGate::new(); assert_eq!(g.on_key(VK_SPACE, true, false, 0, true), Some(LookAction::Toggle)); assert_eq!(g.on_key(VK_SPACE, false, false, 100, true), None); }
    #[test] fn holding_space_closes_on_release() { let mut g = KeyGate::new(); g.on_key(VK_SPACE, true, false, 0, true); assert_eq!(g.on_key(VK_SPACE, true, false, 300, true), None); assert_eq!(g.on_key(VK_SPACE, false, false, 800, true), Some(LookAction::Close)); }
    /// If another key was pressed while Space was down and Space is released within its guard time, the state must not stick.
    #[test] fn space_release_inside_guard_is_not_lost() {
        let mut g = KeyGate::new();
        assert_eq!(g.on_key(VK_SPACE, true, false, 0, true), Some(LookAction::Toggle));
        g.on_key(0x41, true, false, 100, true);
        assert_eq!(g.on_key(VK_SPACE, false, false, 900, true), None);
        // the next press is not to be taken for automatic repeat, the release is not to make a false action
        assert_eq!(g.on_key(VK_SPACE, true, false, 3000, true), Some(LookAction::Toggle));
        assert_eq!(g.on_key(VK_SPACE, false, false, 3100, true), None);
    }
    /// Issue 404: when the preview's controls were used while Space was down, its release does not close the window; the next hold closes again.
    #[test] fn using_the_preview_while_holding_space_keeps_it_open() {
        let mut g = KeyGate::new();
        assert_eq!(g.on_key(VK_SPACE, true, false, 0, true), Some(LookAction::Toggle));
        g.pointer_used();
        assert_eq!(g.on_key(VK_SPACE, true, false, 400, true), None, "auto-repeat");
        assert_eq!(g.on_key(VK_SPACE, false, false, 2000, true), None, "the preview stays");
        g.pointer_used(); // (a click with Space up changes nothing)
        assert_eq!(g.on_key(VK_SPACE, true, false, 3000, true), Some(LookAction::Toggle));
        assert_eq!(g.on_key(VK_SPACE, false, false, 3900, true), Some(LookAction::Close));
    }
    #[test] fn typing_guard() { let mut g = KeyGate::new(); assert_eq!(g.on_key(0x41 /*A*/, true, false, 0, true), None); assert_eq!(g.on_key(VK_SPACE, true, false, 500, true), None); assert_eq!(g.on_key(VK_SPACE, true, false, 1600, true), Some(LookAction::Toggle)); }
    #[test] fn foreground_change_clears_guard() { let mut g = KeyGate::new(); g.on_key(0x41, true, false, 0, true); g.foreground_changed(); assert_eq!(g.on_key(VK_SPACE, true, false, 10, true), Some(LookAction::Toggle)); }
    #[test] fn modifiers_ignored() { let mut g = KeyGate::new(); assert_eq!(g.on_key(VK_SPACE, true, true, 0, true), None); }
    #[test] fn other_keys() { let mut g = KeyGate::new(); assert_eq!(g.on_key(VK_RETURN, true, false, 0, true), Some(LookAction::RunAndClose)); assert_eq!(g.on_key(VK_ESCAPE, false, false, 10, true), Some(LookAction::Close)); assert_eq!(g.on_key(VK_DOWN, false, false, 20, true), Some(LookAction::SelectionMoved)); assert_eq!(g.on_key(VK_F11, true, false, 30, true), Some(LookAction::Fullscreen)); }
    #[test] fn wrong_target() { let mut g = KeyGate::new(); assert_eq!(g.on_key(VK_SPACE, true, false, 0, false), None); }
}
