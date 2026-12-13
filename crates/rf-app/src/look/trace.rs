//! `BUNKER_LOOK_TRACE=1`: writes the time since the showing to stderr (each event once).

use std::sync::Mutex;
use std::time::Instant;

static STATE: Mutex<Option<(Instant, Vec<&'static str>)>> = Mutex::new(None);

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BUNKER_LOOK_TRACE").is_some())
}

/// A new showing started.
pub fn start() {
    if on() {
        *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), Vec::new()));
    }
}

/// An event (written the first time it is seen in this showing).
pub fn mark(what: &'static str) {
    if !on() {
        return;
    }
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, seen)) = g.as_mut() {
        if !seen.contains(&what) {
            seen.push(what);
            eprintln!("look: {what} {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
        }
    }
}
