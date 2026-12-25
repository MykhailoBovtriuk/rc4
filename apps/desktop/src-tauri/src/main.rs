#![forbid(unsafe_code)]
// Without it a release build on Windows opens a console window next to the tray icon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod access;
mod app;
mod bootstrap;
mod commands;
mod crash;
mod i18n;
mod settings;
mod state;
mod theme;
mod tray;
mod tray_menu;
mod update;
mod when;

use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

fn main() {
    if std::env::args().nth(1).as_deref() == Some(crash::REPORT_ARG) {
        crash::dialog::show();
        return;
    }
    crash::install();
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            crash::note("opened again while running: showing a window");
            app::show_something(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(commands::handler())
        .setup(|app| {
            // Tauri would turn the error into a panic on the event loop; this says what failed.
            if let Err(e) = bootstrap::setup(app.handle()) {
                crash::fatal("rc4 could not start", &*e);
            }
            crash::note("started");
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Destroyed = event {
                crash::note(&format!("window «{}» closed", window.label()));
                if window.label() == app::MAIN {
                    state::set(&window.state::<state::Shared>().paired_name, None);
                }
            }
        })
        .build(tauri::generate_context!());
    let app = match built {
        Ok(app) => app,
        Err(e) => crash::fatal("rc4 could not start", &e),
    };
    app.run(|app, event| match event {
        // Closing the last window must not quit: rc4 keeps serving from the menu bar.
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
        RunEvent::Exit => {
            crash::note("rc4 quit");
            bootstrap::ended();
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => app::show_something(app),
        _ => {
            let _ = app;
        }
    });
}
