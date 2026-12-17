//! Minimizing the front window, also when it is full screen.

use std::thread;
use std::time::Duration;

use objc2::rc::autoreleasepool;
use objc2_app_kit::NSWorkspace;
use rc4_platform::PlatformError;

use crate::ax::{self, Ref};
use crate::{chords, events};

/// `AXFullScreen` turns false when the exit animation (about 0.6 s) starts, not when it ends,
/// and macOS brings back a window minimized during it. Nothing reports the end, so wait it out.
/// Minimizing then takes 0.5 s more, and the core gives an action 2 s in all.
const EXIT_ANIMATION: Duration = Duration::from_millis(900);
const RETRY: Duration = Duration::from_millis(100);
const ATTEMPTS: u32 = 4;

trait Window {
    fn full_screen(&self) -> bool;
    fn leave_full_screen(&self);
    fn minimized(&self) -> bool;
    fn minimize(&self);
}

struct AxWindow(Ref);

impl Window for AxWindow {
    fn full_screen(&self) -> bool {
        ax::flag(self.0.0, "AXFullScreen")
    }

    fn leave_full_screen(&self) {
        ax::set_flag(self.0.0, "AXFullScreen", false);
    }

    fn minimized(&self) -> bool {
        ax::flag(self.0.0, "AXMinimized")
    }

    fn minimize(&self) {
        ax::set_flag(self.0.0, "AXMinimized", true);
    }
}

fn front_window() -> Option<AxWindow> {
    let pid = autoreleasepool(|_| {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .map(|a| a.processIdentifier())
    })?;
    let app = ax::app_element(pid)?;
    ax::attr(app.0, "AXFocusedWindow").map(AxWindow)
}

/// macOS turns ⌘M off for a full-screen window, so that window leaves full screen first.
pub fn minimize_front() -> Result<(), PlatformError> {
    events::ensure_trusted()?;
    match front_window() {
        Some(w) if w.full_screen() => minimize_full_screen(&w, thread::sleep),
        _ => events::post_chord(chords::MINIMIZE),
    }
}

fn minimize_full_screen(
    window: &impl Window,
    mut pause: impl FnMut(Duration),
) -> Result<(), PlatformError> {
    window.leave_full_screen();
    pause(EXIT_ANIMATION);
    for _ in 0..ATTEMPTS {
        if !window.full_screen() {
            window.minimize();
            if window.minimized() {
                return Ok(());
            }
        }
        pause(RETRY);
    }
    Err(PlatformError::Internal(
        "the full-screen window did not minimize".into(),
    ))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    const ANIMATION: Duration = Duration::from_millis(600);

    /// Behaves like a real window: full screen reads false as soon as the exit starts,
    /// and a window minimized before the animation ends comes back.
    #[derive(Default)]
    struct FakeWindow {
        stuck: bool,
        since_exit: Cell<Option<Duration>>,
        minimized: Cell<bool>,
        came_back: Cell<bool>,
    }

    impl FakeWindow {
        fn wait(&self, time: Duration) {
            self.since_exit.set(self.since_exit.get().map(|t| t + time));
        }
    }

    impl Window for FakeWindow {
        fn full_screen(&self) -> bool {
            self.since_exit.get().is_none()
        }

        fn leave_full_screen(&self) {
            if !self.stuck {
                self.since_exit.set(Some(Duration::ZERO));
            }
        }

        fn minimized(&self) -> bool {
            self.minimized.get()
        }

        fn minimize(&self) {
            self.minimized.set(true);
            if self.since_exit.get().is_none_or(|t| t < ANIMATION) {
                self.came_back.set(true);
            }
        }
    }

    #[test]
    fn a_full_screen_window_is_minimized_after_the_animation() {
        let w = FakeWindow::default();
        minimize_full_screen(&w, |t| w.wait(t)).unwrap();
        assert!(w.minimized());
        assert!(!w.came_back.get(), "minimized during the exit animation");
    }

    #[test]
    fn a_window_stuck_in_full_screen_is_an_error() {
        let w = FakeWindow {
            stuck: true,
            ..FakeWindow::default()
        };
        let r = minimize_full_screen(&w, |t| w.wait(t));
        assert!(matches!(r, Err(PlatformError::Internal(_))));
        assert!(!w.minimized());
    }
}
