//! The access window: whenever macOS has taken Accessibility from rc4 (a new build after an
//! update or a reinstall loses it, and it can be switched off while rc4 runs), a small window
//! says so and opens the exact System Settings pane. Windows asks for no permission.

use std::time::Duration;

use tauri::{AppHandle, Manager};

const EVERY: Duration = Duration::from_secs(3);

pub async fn watch(app: AppHandle) {
    // Counts a missing permission at start as a loss, so the window shows at once.
    let mut had = true;
    loop {
        let has = granted();
        if lost(had, has) && !onboarding(&app) {
            crate::crash::note("accessibility is not granted: showing the access window");
            crate::app::show_access(&app);
        }
        had = has;
        tokio::time::sleep(EVERY).await;
    }
}

/// Only the moment it goes away: a person who closed the window is not asked every 3 seconds.
fn lost(had: bool, has: bool) -> bool {
    had && !has
}

/// The first-run window has its own permissions step.
fn onboarding(app: &AppHandle) -> bool {
    app.get_webview_window(crate::app::MAIN).is_some()
}

pub fn granted() -> bool {
    #[cfg(target_os = "macos")]
    {
        rc4_platform_macos::permissions::accessibility_granted()
    }
    #[cfg(not(target_os = "macos"))]
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_when_the_permission_goes_away_and_not_again_while_it_stays_away() {
        assert!(lost(true, false));
        assert!(!lost(false, false));
        assert!(!lost(true, true));
        assert!(!lost(false, true));
    }
}
