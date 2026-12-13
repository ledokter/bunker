#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! DirectLook: Quick Look, a process apart from BUNKER.

fn main() {
    rf_app::look::app::main();
}
