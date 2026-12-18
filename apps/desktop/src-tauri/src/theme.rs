//! The theme of the windows and of the phones: chosen in Settings or taken from the system.

use std::time::Duration;

use rc4_proto::Theme;
use serde::{Deserialize, Serialize};
use tauri::window::Color;
use tauri::{AppHandle, Manager};

use crate::state::{Shared, get};

/// The system tells only windows about a new look, and rc4 mostly runs without any.
const TICK: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    Dark,
    Light,
    /// Also any theme this version does not know.
    #[default]
    #[serde(other)]
    System,
}

impl ThemeChoice {
    pub fn resolve(self, system_is_dark: bool) -> Theme {
        match self {
            Self::Dark => Theme::Dark,
            Self::System if system_is_dark => Theme::Dark,
            Self::Light | Self::System => Theme::Light,
        }
    }

    /// `None` leaves the window to the system; the page follows through `prefers-color-scheme`.
    pub fn for_window(self) -> Option<tauri::Theme> {
        match self {
            Self::Dark => Some(tauri::Theme::Dark),
            Self::Light => Some(tauri::Theme::Light),
            Self::System => None,
        }
    }
}

fn system_is_dark() -> bool {
    #[cfg(target_os = "macos")]
    {
        rc4_platform_macos::appearance::system_is_dark()
    }
    #[cfg(windows)]
    {
        rc4_platform_windows::appearance::system_is_dark()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        true
    }
}

pub fn current(app: &AppHandle) -> Theme {
    get(&app.state::<Shared>().settings)
        .theme
        .resolve(system_is_dark())
}

/// What a window shows before its page is drawn: `--surface` of `styles.css`.
pub fn background(theme: Theme) -> Color {
    match theme {
        Theme::Dark => Color(0x17, 0x19, 0x1e, 0xff),
        Theme::Light => Color(0xff, 0xff, 0xff, 0xff),
    }
}

pub fn apply_choice(app: &AppHandle) {
    app.set_theme(get(&app.state::<Shared>().settings).theme.for_window());
    show(app, current(app));
}

fn show(app: &AppHandle, theme: Theme) {
    for window in app.webview_windows().values() {
        let _ = window.set_background_color(Some(background(theme)));
    }
    if let Ok(agent) = app.state::<Shared>().agent() {
        agent.set_theme(theme);
    }
}

/// Passes every change of the system theme on while rc4 runs.
pub async fn follow_system(app: AppHandle) {
    let mut shown = current(&app);
    loop {
        tokio::time::sleep(TICK).await;
        let now = current(&app);
        if now != shown {
            show(&app, now);
            shown = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_system_choice_looks_at_the_system() {
        for dark in [true, false] {
            assert_eq!(ThemeChoice::Dark.resolve(dark), Theme::Dark);
            assert_eq!(ThemeChoice::Light.resolve(dark), Theme::Light);
        }
        assert_eq!(ThemeChoice::System.resolve(true), Theme::Dark);
        assert_eq!(ThemeChoice::System.resolve(false), Theme::Light);
    }

    #[test]
    fn windows_are_left_to_the_system_only_when_asked() {
        assert_eq!(ThemeChoice::System.for_window(), None);
        assert_eq!(ThemeChoice::Light.for_window(), Some(tauri::Theme::Light));
    }
}
