use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use rc4_agent::{Agent, AgentConfig, AgentError};
use rc4_platform::Platform;
use tauri::{AppHandle, Manager};

use crate::settings::Settings;
use crate::state::{DesktopApprover, Shared};
use crate::{app, theme, tray_menu, update};

pub fn data_dir() -> Result<PathBuf, AgentError> {
    match std::env::var_os("RC4_DATA_DIR") {
        Some(dir) => Ok(dir.into()),
        None => rc4_agent::default_data_dir(),
    }
}

#[cfg(feature = "fake")]
fn fake_platform() -> Option<Arc<dyn Platform>> {
    std::env::var_os("RC4_FAKE").map(|_| {
        Arc::new(rc4_platform::fake::FakePlatform::new(
            rc4_proto::ALL_ACTIONS.to_vec(),
        )) as Arc<dyn Platform>
    })
}

#[cfg(not(feature = "fake"))]
fn fake_platform() -> Option<Arc<dyn Platform>> {
    None
}

/// Test builds let a browser test read the QR link instead of scanning it.
#[cfg(feature = "fake")]
fn debug_routes(app: &AppHandle) -> Option<axum::Router> {
    let app = app.clone();
    Some(axum::Router::new().route(
        "/debug/pair-link",
        axum::routing::get(move || {
            let link = app
                .state::<Shared>()
                .agent()
                .map(|a| a.pair_link().url)
                .unwrap_or_default();
            async move { link }
        }),
    ))
}

#[cfg(not(feature = "fake"))]
fn debug_routes(_: &AppHandle) -> Option<axum::Router> {
    None
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "macOS and Windows have adapters; other OSes return an error"
)]
fn platform() -> Result<Arc<dyn Platform>, &'static str> {
    if let Some(p) = fake_platform() {
        return Ok(p);
    }
    #[cfg(target_os = "macos")]
    {
        Ok(Arc::new(rc4_platform_macos::MacPlatform::new()))
    }
    #[cfg(windows)]
    {
        Ok(Arc::new(rc4_platform_windows::WindowsPlatform::new()))
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        Err("there is no adapter for this system yet")
    }
}

/// Built on its own thread: the UI thread belongs to the window library, and an adapter that
/// sets up per-thread state there (COM on Windows) breaks the first window.
fn platform_off_ui_thread() -> Result<Arc<dyn Platform>, Box<dyn std::error::Error>> {
    let built = std::thread::spawn(platform)
        .join()
        .map_err(|_| "the system adapter panicked while starting")??;
    crate::crash::note("system adapter ready");
    Ok(built)
}

/// Returns whether the previous run ended without quitting.
pub fn began() -> bool {
    data_dir().is_ok_and(|dir| crate::crash::running::begin(&dir))
}

/// rc4 is quitting on purpose; the next start must not call it a crash.
pub fn ended() {
    if let Ok(dir) = data_dir() {
        crate::crash::running::end(&dir);
    }
}

fn shared(settings: Settings, settings_path: PathBuf, update_memory: PathBuf) -> Shared {
    Shared {
        agent: OnceLock::new(),
        settings_path,
        settings: Mutex::new(settings),
        ask: Mutex::new(None),
        paired_name: Mutex::new(None),
        connected: Mutex::new(HashMap::default()),
        mdns: Mutex::new(None),
        update: Mutex::new(None),
        updated_to: Mutex::default(),
        update_notes: Mutex::default(),
        update_progress: Mutex::default(),
        update_memory,
        update_wake: tokio::sync::Notify::new(),
    }
}

pub fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let dir = data_dir()?;
    std::fs::create_dir_all(&dir).map_err(|source| AgentError::DataDir {
        path: dir.clone(),
        source,
    })?;
    if began() {
        crate::crash::note(
            "the previous run did not quit normally: a crash, a forced quit or the computer went off",
        );
    }
    let settings_path = dir.join("settings.json");
    let settings = Settings::load(&settings_path);
    app.manage(shared(settings, settings_path, dir.join("update.json")));
    let cfg = AgentConfig {
        extra_routes: if fake_platform().is_some() {
            debug_routes(app)
        } else {
            None
        },
        ..AgentConfig::new(
            dir,
            platform_off_ui_thread()?,
            Arc::new(DesktopApprover { app: app.clone() }),
        )
    };
    let agent = Arc::new(tauri::async_runtime::block_on(Agent::start(cfg))?);
    announce(app, &agent);
    crate::crash::note(&format!(
        "serving at {} ({})",
        address(&app.state::<Shared>(), &agent),
        agent.lan_urls().join(", ")
    ));
    agent.set_natural_scroll(settings.natural_scroll);
    agent.set_language(settings.language);
    let first_run = agent.devices().is_empty();
    let _ = app.state::<Shared>().agent.set(agent.clone());
    theme::apply_choice(app);
    tauri::async_runtime::spawn(theme::follow_system(app.clone()));
    tauri::async_runtime::spawn(async move {
        if let Err(e) = agent.run_until(std::future::pending()).await {
            crate::crash::note(&format!("the server stopped, phones cannot connect: {e}"));
        }
    });

    tray_menu::build_tray(app)?;
    crate::crash::note("tray ready");
    if first_run {
        app::set_dock(app, true);
        app::show_first_run(app);
    } else {
        app::set_dock(app, settings.show_in_dock);
    }
    update::greet(app);
    tauri::async_runtime::spawn(crate::access::watch(app.clone()));
    // Last, so that it sees the first-run window and never restarts under it.
    tauri::async_runtime::spawn(update::run(app.clone()));
    Ok(())
}

/// Re-announced on every IP change would be nicer; for now the address is fixed at start and the
/// QR (which carries the IP) is what keeps working when the network changes.
fn announce(app: &AppHandle, agent: &Agent) {
    let found = rc4_agent::mdns::announce(&rc4_agent::host_name(), agent.port(), &agent.lan_ips());
    crate::state::set(&app.state::<Shared>().mdns, found);
}

pub fn address(shared: &Shared, agent: &Agent) -> String {
    let host = crate::state::with(&shared.mdns, |m| m.as_ref().map(|a| a.host().to_string()));
    match host {
        Some(h) => format!("{h}:{}", agent.port()),
        None => crate::commands::address(&agent.lan_urls()),
    }
}
