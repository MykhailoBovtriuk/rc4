use jiff::ZonedDateTime;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, Wry};

use crate::app::{show_onboarding, show_settings};
use crate::state::{Shared, get};
use crate::tray::{MenuEntry, PhoneView, TrayView, menu_model};
use crate::when;

const TRAY: &str = "rc4";
const TRAY_ICON: &[u8] = include_bytes!("../icons/tray.png");
const TRAY_PAUSED: &[u8] = include_bytes!("../icons/tray-paused.png");

fn tray_view(shared: &Shared) -> TrayView {
    let connected = get(&shared.connected);
    let now = ZonedDateTime::now();
    let update = get(&shared.update).map(|v| v.to_string());
    match shared.agent() {
        Ok(agent) => TrayView {
            paused: agent.paused(),
            phones: agent
                .devices()
                .into_iter()
                .map(|d| PhoneView {
                    connected: connected.contains_key(&d.public_key),
                    last_seen: when::last_seen(d.last_seen, &now, shared.locale()),
                    name: d.name,
                })
                .collect(),
            update,
        },
        Err(_) => TrayView {
            paused: false,
            phones: vec![],
            update,
        },
    }
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let shared = app.state::<Shared>();
    let t = shared.locale();
    let menu = Menu::new(app)?;
    for (i, entry) in menu_model(&tray_view(&shared), t).into_iter().enumerate() {
        match entry {
            MenuEntry::Status(text) | MenuEntry::Header(text) | MenuEntry::Phone(text) => menu
                .append(&MenuItem::with_id(
                    app,
                    format!("info-{i}"),
                    text,
                    false,
                    None::<&str>,
                )?)?,
            MenuEntry::Update(text) => {
                menu.append(&MenuItem::with_id(app, "update", text, true, None::<&str>)?)?;
            }
            MenuEntry::Accept { checked } => menu.append(&CheckMenuItem::with_id(
                app,
                "accept",
                t.t("menuAccept"),
                true,
                checked,
                None::<&str>,
            )?)?,
            MenuEntry::PairPhone => menu.append(&MenuItem::with_id(
                app,
                "pair",
                t.t("menuPairPhone"),
                true,
                None::<&str>,
            )?)?,
            MenuEntry::Settings => menu.append(&MenuItem::with_id(
                app,
                "settings",
                t.t("menuSettings"),
                true,
                Some("CmdOrCtrl+,"),
            )?)?,
            MenuEntry::Quit => menu.append(&MenuItem::with_id(
                app,
                "quit",
                t.t("menuQuit"),
                true,
                Some("CmdOrCtrl+Q"),
            )?)?,
            MenuEntry::Separator => menu.append(&PredefinedMenuItem::separator(app)?)?,
        }
    }
    Ok(menu)
}

fn tray_icon(paused: bool) -> Option<Image<'static>> {
    Image::from_bytes(if paused { TRAY_PAUSED } else { TRAY_ICON }).ok()
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<TrayIcon> {
    let mut builder = TrayIconBuilder::with_id(TRAY)
        .menu(&build_menu(app)?)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "accept" => {
                if let Ok(agent) = app.state::<Shared>().agent() {
                    agent.set_paused(!agent.paused());
                    crate::crash::note(if agent.paused() {
                        "commands from phones paused"
                    } else {
                        "commands from phones accepted"
                    });
                }
                refresh_tray(app);
                let _ = tauri::Emitter::emit(app, crate::state::CHANGED, ());
            }
            "update" => crate::app::show_update(app),
            "pair" => show_onboarding(app, true),
            "settings" => show_settings(app),
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = tray_icon(false) {
        builder = builder.icon_templated(icon);
    }
    builder.build(app)
}

pub fn refresh_tray(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = handle.tray_by_id(TRAY) else {
            return;
        };
        if let Ok(menu) = build_menu(&handle) {
            let _ = tray.set_menu(Some(menu));
        }
        let paused = handle.state::<Shared>().agent().is_ok_and(|a| a.paused());
        let _ = tray.set_icon_templated(tray_icon(paused));
    });
}
