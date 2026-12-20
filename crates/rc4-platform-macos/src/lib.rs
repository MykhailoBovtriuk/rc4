#![cfg(target_os = "macos")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "FFI values (counts, pixels, volumes) are bounded by the OS APIs that return them"
)]

pub mod appearance;
mod apps;
mod audio;
mod ax;
mod brightness;
pub mod chords;
mod events;
mod ffi;
pub mod hotkeys;
pub mod kind;
pub mod menu;
pub mod nowplaying;
pub mod permissions;
mod platform;
mod system;
mod window;

pub use platform::{MacPlatform, capabilities_for};

/// `NSWorkspace` refreshes its running and frontmost apps only through the
/// main event loop; without it the app list freezes at its first read. Runs
/// `NSApplication` with no Dock icon. Panics off the main thread; never returns.
pub fn run_main_loop() -> ! {
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    let mtm = objc2::MainThreadMarker::new().expect("run_main_loop must run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
    loop {
        app.run();
    }
}
