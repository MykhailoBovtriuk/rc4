//! Privacy & Security switches the desktop app shows and opens.

use std::process::Command;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub fn accessibility_granted() -> bool {
    crate::events::accessibility_trusted()
}

pub fn screen_recording_granted() -> bool {
    unsafe { CGPreflightScreenCaptureAccess() }
}

/// macOS shows its own prompt only the first time; after a refusal only the Settings pane helps,
/// so the pane is opened as well.
pub fn request_accessibility() {
    if !crate::events::request_accessibility_prompt() {
        open_pane("Privacy_Accessibility");
    }
}

pub fn request_screen_recording() {
    if !unsafe { CGRequestScreenCaptureAccess() } {
        open_pane("Privacy_ScreenCapture");
    }
}

fn open_pane(anchor: &str) {
    let url = format!("x-apple.systempreferences:com.apple.preference.security?{anchor}");
    let _ = Command::new("/usr/bin/open").arg(url).spawn();
}
