//! Looks for a newer rc4 at launch and once a day, then offers it or installs it.

mod install;
mod progress;
mod release;
mod schedule;

use std::time::{Duration, SystemTime};

use semver::Version;
use tauri::{AppHandle, Emitter as _, Manager};
use tauri_plugin_opener::OpenerExt as _;

pub use install::now as install_now;
pub use progress::Progress;

use crate::state::{CHANGED, Shared, get, set, with};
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

pub async fn run(app: AppHandle) {
    let mut clock = Clock::default();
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
        act(&app, &mut failed).await;
        let shared = app.state::<Shared>();
        tokio::select! {
            () = tokio::time::sleep(TICK) => {}
            () = shared.update_wake.notified() => {}
        }
    }
}

/// «What's new» next to the «Update» button.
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
        Ok((found, notes)) => {
            let shared = app.state::<Shared>();
            let found = schedule::offered(found, &Memory::load(&shared.update_memory));
            set(&shared.update_notes, notes);
            let before = get(&shared.update);
            if before != found {
                if let Some(v) = &found {
                    crate::crash::note(&format!("update: found {v}"));
                }
                set(&shared.update, found);
                // A failure of the old version says nothing about the new one.
                with(&shared.update_progress, |p| {
                    if !p.busy() {
                        *p = Progress::Idle;
                    }
                });
                tray_menu::refresh_tray(app);
                let _ = app.emit(CHANGED, ());
            }
            true
        }
        Err(e) => {
            crate::crash::note(&format!("update check: {e}"));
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

/// The newest version above `current` and what changed since `current`.
async fn find(
    current: &Version,
    beta: bool,
) -> Result<(Option<Version>, Vec<String>), UpdateError> {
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
    let found = release::newer(&releases, current, beta);
    let notes = found
        .as_ref()
        .map_or_default(|f| release::notes(&releases, current, f));
    Ok((found, notes))
}

/// Run once at start: after a self-installed update says «Updated to X», once. The access
/// window shows the same words when the update cost the Accessibility permission.
pub fn greet(app: &AppHandle) {
    let shared = app.state::<Shared>();
    let current = &app.package_info().version;
    let mut memory = Memory::load(&shared.update_memory);
    if !schedule::just_updated(&memory, current) {
        return;
    }
    crate::crash::note(&format!("update: now running {current}"));
    set(&shared.updated_to, Some(current.clone()));
    memory.greeted = Some(current.clone());
    if let Err(e) = memory.save(&shared.update_memory) {
        crate::crash::note(&format!("update: {e}"));
    }
    if crate::access::granted() {
        let text = shared
            .locale()
            .with("notifyUpdated", "version", &current.to_string());
        app::notify(app, &text);
    }
}

/// «Check for updates»: asks GitHub now, a skipped version included. `Ok(None)` means this is
/// the latest version.
pub async fn check_now(app: &AppHandle) -> Result<Option<Version>, String> {
    let shared = app.state::<Shared>();
    let beta = get(&shared.settings).wants_beta();
    let (found, notes) = find(&app.package_info().version, beta).await.map_err(|e| {
        crate::crash::note(&format!("update check by hand: {e}"));
        e.to_string()
    })?;
    if let Some(v) = &found {
        let mut memory = Memory::load(&shared.update_memory);
        if schedule::unskip(&mut memory, v)
            && let Err(e) = memory.save(&shared.update_memory)
        {
            crate::crash::note(&format!("update: {e}"));
        }
    }
    crate::crash::note(&format!("update check by hand: {found:?}"));
    set(&shared.update_notes, notes);
    if get(&shared.update) != found {
        set(&shared.update, found.clone());
        with(&shared.update_progress, |p| {
            if !p.busy() {
                *p = Progress::Idle;
            }
        });
        tray_menu::refresh_tray(app);
        let _ = app.emit(CHANGED, ());
    }
    Ok(found)
}

/// «Skip this version»: the card, the tray item and the banner go away until a newer one.
pub fn skip(app: &AppHandle) {
    let shared = app.state::<Shared>();
    let Some(version) = get(&shared.update) else {
        return;
    };
    if get(&shared.update_progress).busy() {
        return;
    }
    let mut memory = Memory::load(&shared.update_memory);
    memory.skipped = Some(version.clone());
    if let Err(e) = memory.save(&shared.update_memory) {
        crate::crash::note(&format!("update: cannot remember the skip: {e}"));
    }
    crate::crash::note(&format!("update: {version} skipped"));
    set(&shared.update, None);
    set(&shared.update_progress, Progress::Idle);
    tray_menu::refresh_tray(app);
    let _ = app.emit(CHANGED, ());
}

/// The memory is read again each time: the «Update» button writes it too.
async fn act(app: &AppHandle, failed: &mut Option<Version>) {
    let shared = app.state::<Shared>();
    let Some(found) = get(&shared.update) else {
        return;
    };
    if get(&shared.update_progress).busy() {
        return;
    }
    let mut memory = Memory::load(&shared.update_memory);
    let decide = |memory: &Memory, failed: Option<&Version>| {
        let now = Situation {
            auto: get(&shared.settings).auto_update,
            idle: idle(app),
            failed,
        };
        next_step(&found, memory, &now)
    };
    let mut step = decide(&memory, failed.as_ref());
    if step == Step::Install {
        let Err(e) = install::quietly(app, &found).await else {
            return;
        };
        install::failed(app, &found, &e);
        *failed = Some(found.clone());
        memory = Memory::load(&shared.update_memory);
        step = decide(&memory, failed.as_ref());
    }
    if step == Step::Notify {
        offer(app, &found);
        memory.notified = Some(found);
        if let Err(e) = memory.save(&shared.update_memory) {
            crate::crash::note(&format!("update: {e}"));
        }
    }
}

/// A banner always; the settings window with the «Update» button only when no phone is
/// connected, so it never pops up under someone working from the phone.
fn offer(app: &AppHandle, found: &Version) {
    let text = app
        .state::<Shared>()
        .locale()
        .with("notifyUpdate", "version", &found.to_string());
    app::notify(app, &text);
    if with(&app.state::<Shared>().connected, |m| m.is_empty()) {
        app::show_update(app);
    }
}
