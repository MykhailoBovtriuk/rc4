//! Looks for a newer rc4 at launch and once a day, then tells about it or installs it.

mod release;
mod schedule;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use semver::Version;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt as _;
use tauri_plugin_updater::UpdaterExt as _;

use crate::state::{Shared, get, set, with};
use crate::{app, tray_menu};
use release::Release;
use schedule::{Clock, Memory, Situation, Step, next_step};

const TICK: Duration = Duration::from_mins(1);
const TIMEOUT: Duration = Duration::from_secs(20);
const RELEASES: &str = "https://api.github.com/repos/MykhailoBovtriuk/rc4/releases?per_page=30";

#[derive(Debug, thiserror::Error)]
enum UpdateError {
    #[error("cannot read the release list: {0}")]
    Http(#[from] reqwest::Error),
    #[error("the release list is not what GitHub usually sends: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Updater(#[from] tauri_plugin_updater::Error),
    #[error("bad manifest address: {0}")]
    Address(String),
    #[error("release {wanted} has no update file for this computer, it offers {offered:?}")]
    NotOffered {
        wanted: Version,
        offered: Option<String>,
    },
    #[error("cannot remember the update attempt: {0}")]
    Memory(#[from] std::io::Error),
}

pub async fn run(app: AppHandle, memory_path: PathBuf) {
    let mut clock = Clock::default();
    let mut memory = Memory::load(&memory_path);
    let mut failed = None;
    loop {
        let beta = get(&app.state::<Shared>().settings).wants_beta();
        if clock.due(SystemTime::now(), beta) {
            let ok = check(&app, beta).await;
            clock.checked(SystemTime::now(), beta, ok);
            if ok {
                failed = None;
            }
        }
        act(&app, &mut memory, &memory_path, &mut failed).await;
        let shared = app.state::<Shared>();
        tokio::select! {
            () = tokio::time::sleep(TICK) => {}
            () = shared.update_wake.notified() => {}
        }
    }
}

pub fn open_page(app: &AppHandle) {
    if let Some(version) = get(&app.state::<Shared>().update) {
        let _ = app.opener().open_url(release::page(&version), None::<&str>);
    }
}

/// No phone connected and no window open: a restart bothers nobody.
fn idle(app: &AppHandle) -> bool {
    with(&app.state::<Shared>().connected, |m| m.is_empty()) && app.webview_windows().is_empty()
}

fn switches(app: &AppHandle) -> (bool, bool) {
    let settings = get(&app.state::<Shared>().settings);
    (settings.auto_update, settings.wants_beta())
}

async fn check(app: &AppHandle, beta: bool) -> bool {
    match find(&app.package_info().version, beta).await {
        Ok(found) => {
            set(&app.state::<Shared>().update, found);
            tray_menu::refresh_tray(app);
            true
        }
        Err(e) => {
            eprintln!("rc4: update check: {e}");
            false
        }
    }
}

/// Test builds can read the list from a local server.
fn releases_url() -> String {
    #[cfg(feature = "fake")]
    if let Ok(url) = std::env::var("RC4_RELEASES_URL") {
        return url;
    }
    RELEASES.to_string()
}

async fn find(current: &Version, beta: bool) -> Result<Option<Version>, UpdateError> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("rc4/", env!("CARGO_PKG_VERSION")))
        .timeout(TIMEOUT)
        .build()?;
    let response = client
        .get(releases_url())
        .send()
        .await?
        .error_for_status()?;
    let releases: Vec<Release> = serde_json::from_slice(&response.bytes().await?)?;
    Ok(release::newer(&releases, current, beta))
}

async fn act(app: &AppHandle, memory: &mut Memory, path: &Path, failed: &mut Option<Version>) {
    let shared = app.state::<Shared>();
    let Some(found) = get(&shared.update) else {
        return;
    };
    let decide = |memory: &Memory, failed: Option<&Version>| {
        let now = Situation {
            auto: get(&shared.settings).auto_update,
            idle: idle(app),
            failed,
        };
        next_step(&found, memory, &now)
    };
    let mut step = decide(memory, failed.as_ref());
    if step == Step::Install {
        let Err(e) = install(app, &found, memory, path).await else {
            return;
        };
        eprintln!("rc4: update to {found}: {e}");
        *failed = Some(found.clone());
        step = decide(memory, failed.as_ref());
    }
    if step == Step::Notify {
        let text = shared
            .locale()
            .with("notifyUpdate", "version", &found.to_string());
        app::notify(app, &text);
        memory.notified = Some(found);
        if let Err(e) = memory.save(path) {
            eprintln!("rc4: {e}");
        }
    }
}

/// Returns without installing when the switches changed during the wait; otherwise rc4 restarts.
async fn install(
    app: &AppHandle,
    version: &Version,
    memory: &mut Memory,
    path: &Path,
) -> Result<(), UpdateError> {
    let wanted = switches(app);
    let address = release::manifest(version);
    let manifest = tauri::Url::parse(&address).map_err(|_| UpdateError::Address(address))?;
    let offer = app
        .updater_builder()
        .endpoints(vec![manifest])?
        .build()?
        .check()
        .await?;
    let Some(update) = offer.as_ref().filter(|u| u.version == version.to_string()) else {
        return Err(UpdateError::NotOffered {
            wanted: version.clone(),
            offered: offer.map(|u| u.version),
        });
    };
    let bytes = update.download(|_, _| {}, || {}).await?;
    // The download takes a while: a phone may have connected since.
    while !idle(app) {
        tokio::time::sleep(TICK).await;
    }
    if switches(app) != wanted {
        return Ok(());
    }
    // Saved first: if the new build still reports the old number, it must not install itself again.
    memory.attempted = Some(version.clone());
    memory.save(path)?;
    update.install(&bytes)?;
    app.restart()
}
