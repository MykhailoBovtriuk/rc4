#![forbid(unsafe_code)]
// Without it a release build on Windows opens a console window next to the tray icon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bootstrap;
mod commands;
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
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            app::show_something(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::status,
            commands::new_code,
            commands::open_permission,
            commands::hide_window,
            commands::revoke,
            commands::set_settings,
            commands::pair_phone,
        ])
        .setup(|app| {
            bootstrap::setup(app.handle()).inspect_err(|e| {
                eprintln!("rc4: {e}");
            })
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Destroyed = event
                && window.label() == app::MAIN
            {
                state::set(&window.state::<state::Shared>().paired_name, None);
            }
        })
        .build(tauri::generate_context!())
        .expect("rc4 failed to start");
    app.run(|app, event| match event {
        // Closing the last window must not quit: rc4 keeps serving from the menu bar.
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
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
