use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_notification::NotificationExt as _;

use crate::state::{Shared, get};
use crate::theme;

pub const MAIN: &str = "main";
pub const SETTINGS: &str = "settings";
pub const ACCESS: &str = "access";

pub fn set_dock(app: &AppHandle, visible: bool) {
    #[cfg(target_os = "macos")]
    {
        let policy = if visible {
            tauri::ActivationPolicy::Regular
        } else {
            tauri::ActivationPolicy::Accessory
        };
        let _ = app.set_activation_policy(policy);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (app, visible);
}

pub fn apply_autostart(app: &AppHandle, on: bool) {
    // Test runs with their own data folder must not register a login item for a throwaway build.
    if std::env::var_os("RC4_DATA_DIR").is_some() {
        return;
    }
    let launcher = app.autolaunch();
    let _ = if on {
        launcher.enable()
    } else {
        launcher.disable()
    };
}

pub fn notify(app: &AppHandle, body: &str) {
    let _ = app.notification().builder().title("rc4").body(body).show();
}

fn open_window(app: &AppHandle, label: &str, url: &str, title: &str, size: (f64, f64)) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }
    let choice = get(&app.state::<Shared>().settings).theme;
    let built = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
        .title(title)
        .inner_size(size.0, size.1)
        .resizable(false)
        .maximizable(false)
        .theme(choice.for_window())
        .background_color(theme::background(theme::current(app)))
        .center()
        .focused(true)
        .build();
    match built {
        Ok(w) => {
            let _ = w.set_focus();
        }
        // Without the web view (WebView2 on Windows) no window can open, and the person would
        // see nothing at all.
        Err(e) => crate::crash::fail("could not open a window", &e),
    }
    #[cfg(target_os = "macos")]
    let _ = app.show();
}

pub fn show_onboarding(app: &AppHandle, pair: bool) {
    let url = if pair {
        "index.html#pair"
    } else {
        "index.html"
    };
    open_window(app, MAIN, url, "rc4", (720.0, 520.0));
}

pub fn show_settings(app: &AppHandle) {
    let title = app.state::<Shared>().locale().t("settingsTitle");
    open_window(app, SETTINGS, "index.html#settings", &title, (760.0, 520.0));
}

/// Settings opened on General, where the «Update» button and its progress are.
pub fn show_update(app: &AppHandle) {
    let title = app.state::<Shared>().locale().t("settingsTitle");
    open_window(
        app,
        SETTINGS,
        "index.html#settings/general",
        &title,
        (760.0, 520.0),
    );
}

/// «rc4 needs Accessibility», with the button to the exact System Settings pane.
pub fn show_access(app: &AppHandle) {
    let title = app.state::<Shared>().locale().t("accessWindowTitle");
    open_window(app, ACCESS, "index.html#access", &title, (480.0, 520.0));
}

/// The page redraws itself in the new language, the title bar does not.
pub fn retitle_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(SETTINGS) {
        let _ = w.set_title(&app.state::<Shared>().locale().t("settingsTitle"));
    }
}

/// The Dock icon (when shown) and a second launch open whatever the person most likely wants.
pub fn show_something(app: &AppHandle) {
    let paired = app
        .state::<Shared>()
        .agent()
        .is_ok_and(|a| !a.devices().is_empty());
    if paired {
        show_settings(app);
    } else {
        show_onboarding(app, false);
    }
}
