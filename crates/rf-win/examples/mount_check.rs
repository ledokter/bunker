//! Mounts each image given and prints the drive letters it got (rf_win::diskimage). Unmount with Explorer's Eject.
fn main() {
    for a in std::env::args().skip(1) {
        match rf_win::diskimage::mount(std::path::Path::new(&a), &mut |_, _| {}, &|| false) {
            Ok(m) => println!("{a}: {:?} ({})", m.letters, m.attached.display()),
            Err(e) => println!("{a}: FAILED {e:#}"),
        }
    }
}
