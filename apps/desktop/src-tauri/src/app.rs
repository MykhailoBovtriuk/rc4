use std::sync::{Mutex, PoisonError};
use std::thread::JoinHandle;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_notification::NotificationExt as _;

use crate::state::{Shared, get};
use crate::theme;

pub const MAIN: &str = "main";
pub const SETTINGS: &str = "settings";
pub const ACCESS: &str = "access";

const ONBOARDING_SIZE: (f64, f64) = (720.0, 520.0);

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
    let done = if on {
        launcher.enable()
    } else {
        launcher.disable()
    };
    if let Err(e) = done {
        crate::crash::note(&format!("start at login (on: {on}): {e}"));
    }
}

pub fn notify(app: &AppHandle, body: &str) {
    let _ = app.notification().builder().title("rc4").body(body).show();
}

/// Runs `job` on its own thread, one job at a time, so that a second click finds the window the
/// first one is still opening.
fn off_ui_thread(job: impl FnOnce() + Send + 'static) -> JoinHandle<()> {
    static TURN: Mutex<()> = Mutex::new(());
    std::thread::spawn(move || {
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        job();
    })
}

/// Commands and menu events run on the UI thread, and there building a window deadlocks on
/// Windows: `WebView2` needs that same thread (see `WebviewWindowBuilder::new`).
fn open_window(
    app: &AppHandle,
    label: &'static str,
    url: &'static str,
    title: String,
    size: (f64, f64),
) {
    let app = app.clone();
    off_ui_thread(move || open_window_here(&app, label, url, &title, size));
}

fn open_window_here(app: &AppHandle, label: &str, url: &str, title: &str, size: (f64, f64)) {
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
            crate::crash::note(&format!("window «{label}» opened"));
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
    open_window(app, MAIN, url, "rc4".into(), ONBOARDING_SIZE);
}

/// For `setup` only: the window is there on return, so the access watch and the updater that
/// start next see it. Tauri allows building a window right in the setup hook.
pub fn show_first_run(app: &AppHandle) {
    open_window_here(app, MAIN, "index.html", "rc4", ONBOARDING_SIZE);
}

pub fn show_settings(app: &AppHandle) {
    let title = app.state::<Shared>().locale().t("settingsTitle");
    open_window(app, SETTINGS, "index.html#settings", title, (760.0, 520.0));
}

/// Settings opened on General, where the «Update» button and its progress are.
pub fn show_update(app: &AppHandle) {
    let title = app.state::<Shared>().locale().t("settingsTitle");
    open_window(
        app,
        SETTINGS,
        "index.html#settings/general",
        title,
        (760.0, 520.0),
    );
}

/// «rc4 needs Accessibility», with the button to the exact System Settings pane.
pub fn show_access(app: &AppHandle) {
    let title = app.state::<Shared>().locale().t("accessWindowTitle");
    open_window(app, ACCESS, "index.html#access", title, (480.0, 520.0));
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn a_window_is_opened_off_the_calling_thread_and_one_at_a_time() {
        let caller = std::thread::current().id();
        let (release, held) = mpsc::channel::<()>();
        let (tell, told) = mpsc::channel();
        let second = tell.clone();
        // Returns while the first job is still held: a caller on the UI thread stays free.
        let a = off_ui_thread(move || {
            tell.send(("first", std::thread::current().id())).unwrap();
            held.recv().unwrap();
            tell.send(("first done", std::thread::current().id()))
                .unwrap();
        });
        let (name, thread) = told.recv().unwrap();
        assert_eq!(name, "first");
        assert_ne!(thread, caller);
        let b = off_ui_thread(move || {
            second
                .send(("second", std::thread::current().id()))
                .unwrap();
        });
        release.send(()).unwrap();
        a.join().unwrap();
        b.join().unwrap();
        let rest: Vec<_> = told.iter().map(|(name, _)| name).collect();
        assert_eq!(rest, ["first done", "second"]);
    }
}
