#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive State, AppHandle and arguments by value"
)]

use qrcode::QrCode;
use qrcode::render::svg;
use rc4_core::b64;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::settings::Settings;
use crate::state::{Ask, CHANGED, Shared, get, set, with};
use crate::{app, bootstrap, crash, theme, tray_menu, update};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pair {
    url: String,
    qr_svg: String,
    expires_at_ms: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    key: String,
    name: String,
    connected: bool,
    last_seen_ms: u64,
}

#[derive(Serialize)]
pub struct Perms {
    accessibility: bool,
    screen: bool,
}

/// A newer version and how far its update got.
#[derive(Serialize)]
pub struct UpdateView {
    version: String,
    notes: Vec<String>,
    #[serde(flatten)]
    progress: update::Progress,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    lang: &'static str,
    version: String,
    /// This build is an update rc4 just installed.
    updated_to: Option<String>,
    update: Option<UpdateView>,
    os: &'static str,
    address: String,
    log_path: String,
    pair: Option<Pair>,
    devices: Vec<Device>,
    paused: bool,
    asking: Option<Ask>,
    paired_name: Option<String>,
    perms: Perms,
    settings: Settings,
}

fn qr_svg(url: &str) -> String {
    QrCode::new(url.as_bytes()).map_or_default(|code| {
        code.render::<svg::Color>()
            .quiet_zone(false)
            .dark_color(svg::Color("#0D0E11"))
            .light_color(svg::Color("#F2F3F5"))
            .build()
    })
}

/// Host and port without the scheme, as people type it.
pub fn address(urls: &[String]) -> String {
    urls.first().map_or_default(|u| {
        u.trim_start_matches("http://")
            .trim_end_matches('/')
            .to_string()
    })
}

fn perms() -> Perms {
    #[cfg(target_os = "macos")]
    {
        use rc4_platform_macos::permissions as p;
        Perms {
            accessibility: p::accessibility_granted(),
            screen: p::screen_recording_granted(),
        }
    }
    #[cfg(not(target_os = "macos"))]
    Perms {
        accessibility: true,
        screen: true,
    }
}

#[tauri::command]
pub fn status(
    with_pair: bool,
    app: AppHandle,
    shared: State<'_, Shared>,
) -> Result<Status, String> {
    let agent = shared.agent()?;
    let connected = get(&shared.connected);
    let pair = with_pair.then(|| {
        let link = agent.pair_link();
        Pair {
            qr_svg: qr_svg(&link.url),
            url: link.url,
            expires_at_ms: link.expires_at_ms,
        }
    });
    Ok(Status {
        lang: shared.locale().lang,
        version: app.package_info().version.to_string(),
        updated_to: get(&shared.updated_to).map(|v| v.to_string()),
        update: get(&shared.update).map(|v| UpdateView {
            version: v.to_string(),
            notes: get(&shared.update_notes),
            progress: get(&shared.update_progress),
        }),
        os: if cfg!(windows) { "windows" } else { "macos" },
        address: bootstrap::address(&shared, agent),
        log_path: crash::log::dir()
            .map_or_default(|d| d.join(crash::log::FILE).display().to_string()),
        pair,
        devices: agent
            .devices()
            .into_iter()
            .map(|d| Device {
                key: b64::encode(&d.public_key),
                connected: connected.contains_key(&d.public_key),
                name: d.name,
                last_seen_ms: d.last_seen,
            })
            .collect(),
        paused: agent.paused(),
        asking: get(&shared.ask),
        paired_name: get(&shared.paired_name),
        perms: perms(),
        settings: get(&shared.settings),
    })
}

#[tauri::command]
pub fn new_code(shared: State<'_, Shared>) -> Result<(), String> {
    shared.agent()?.new_pair_link();
    Ok(())
}

#[tauri::command]
pub fn open_permission(name: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use rc4_platform_macos::permissions as p;
        match name.as_str() {
            "accessibility" => p::request_accessibility(),
            "screen" => p::request_screen_recording(),
            _ => return Err(format!("unknown permission {name}")),
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    Err(format!("unknown permission {name}"))
}

/// «Hide window» on «Done»: from now on rc4 lives in the menu bar and starts with the Mac.
#[tauri::command]
pub fn hide_window(window: WebviewWindow, app: AppHandle, shared: State<'_, Shared>) {
    set(&shared.paired_name, None);
    let settings = get(&shared.settings);
    app::apply_autostart(&app, settings.autostart);
    app::set_dock(&app, settings.show_in_dock);
    let _ = window.close();
}

#[tauri::command]
pub fn revoke(key: String, app: AppHandle, shared: State<'_, Shared>) -> Result<(), String> {
    let bytes = b64::decode(&key).ok_or("bad device key")?;
    let key: [u8; 32] = bytes.try_into().map_err(|_| "bad device key".to_string())?;
    shared.agent()?.revoke(&key).map_err(|e| e.to_string())?;
    let name = with(&shared.connected, |m| m.remove(&key));
    crash::note(&format!("phone removed in Settings (connected: {name:?})"));
    changed(&app);
    Ok(())
}

#[tauri::command]
pub fn set_settings(
    settings: Settings,
    app: AppHandle,
    shared: State<'_, Shared>,
) -> Result<(), String> {
    let old = get(&shared.settings);
    settings
        .save(&shared.settings_path)
        .map_err(|e| e.to_string())?;
    set(&shared.settings, settings);
    crash::note(&format!("settings changed: {settings:?}"));
    if old.autostart != settings.autostart {
        app::apply_autostart(&app, settings.autostart);
    }
    if old.show_in_dock != settings.show_in_dock {
        app::set_dock(&app, settings.show_in_dock);
        if let Some(w) = app.get_webview_window(app::SETTINGS) {
            let _ = w.set_focus();
        }
    }
    if (old.auto_update, old.beta_updates) != (settings.auto_update, settings.beta_updates) {
        shared.update_wake.notify_one();
    }
    if old.language != settings.language {
        app::retitle_settings(&app);
    }
    if old.theme != settings.theme {
        theme::apply_choice(&app);
    }
    let agent = shared.agent()?;
    agent.set_natural_scroll(settings.natural_scroll);
    agent.set_language(settings.language);
    changed(&app);
    Ok(())
}

#[tauri::command]
pub fn pair_phone(app: AppHandle) {
    app::show_onboarding(&app, true);
}

/// From the first-run window, without going up to the menu bar.
#[tauri::command]
pub fn open_settings(app: AppHandle) {
    app::show_settings(&app);
}

/// The access window closes itself once the permission is there.
#[tauri::command]
pub fn close_window(window: WebviewWindow) {
    let _ = window.close();
}

#[tauri::command]
pub fn install_update(app: AppHandle) {
    tauri::async_runtime::spawn(update::install_now(app));
}

/// The version found, or `None` when this one is the latest.
#[tauri::command]
pub async fn check_updates(app: AppHandle) -> Result<Option<String>, String> {
    update::check_now(&app)
        .await
        .map(|v| v.map(|v| v.to_string()))
}

#[tauri::command]
pub fn skip_update(app: AppHandle) {
    update::skip(&app);
}

#[tauri::command]
pub fn open_release_page(app: AppHandle) {
    update::open_page(&app);
}

/// Settings → General → Logs.
#[tauri::command]
pub fn open_logs() -> Result<(), String> {
    let dir = crash::log::dir().ok_or("no log folder on this system")?;
    crash::dialog::open_folder(&dir).map_err(|e| {
        crash::note(&format!("cannot open the log folder: {e}"));
        e.to_string()
    })
}

/// Every command the windows may call.
pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        status,
        new_code,
        open_permission,
        hide_window,
        revoke,
        set_settings,
        pair_phone,
        open_settings,
        close_window,
        install_update,
        skip_update,
        check_updates,
        open_release_page,
        open_logs,
    ]
}

fn changed(app: &AppHandle) {
    let _ = app.emit(CHANGED, ());
    tray_menu::refresh_tray(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_drops_scheme_and_slash() {
        assert_eq!(
            address(&["http://192.168.1.10:47801/".into()]),
            "192.168.1.10:47801"
        );
        assert_eq!(address(&[]), "");
    }

    #[test]
    fn qr_is_an_svg_in_design_colors() {
        let svg = qr_svg("http://192.168.1.10:47800/#pair=abc&k=def");
        assert!(svg.starts_with("<?xml") || svg.starts_with("<svg"), "{svg}");
        assert!(svg.contains("#0D0E11"));
    }
}
