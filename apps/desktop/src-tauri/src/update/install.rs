//! Downloads the signed update of one version with visible progress, installs it and restarts.

use semver::Version;
use tauri::{AppHandle, Emitter as _, Manager};
use tauri_plugin_updater::{Update, UpdaterExt as _};

use super::schedule::Memory;
use super::{TICK, UpdateError, idle, release, switches};
use crate::state::{CHANGED, Shared, get, set, with};

/// The «Update» button: no waiting for a quiet moment, the person asked for it.
pub async fn now(app: AppHandle) {
    let Some(version) = get(&app.state::<Shared>().update) else {
        return;
    };
    if !begin(&app) {
        return;
    }
    let Err(e) = asked(&app, &version).await;
    failed(&app, &version, &e);
}

async fn asked(
    app: &AppHandle,
    version: &Version,
) -> Result<std::convert::Infallible, UpdateError> {
    let (update, bytes) = download(app, version).await?;
    finish(app, version, &update, &bytes)
}

/// Automatic updates: returns without installing when the switches changed during the wait;
/// otherwise rc4 restarts.
pub async fn quietly(app: &AppHandle, version: &Version) -> Result<(), UpdateError> {
    if !begin(app) {
        return Ok(());
    }
    let wanted = switches(app);
    let (update, bytes) = download(app, version).await?;
    // The download takes a while: a phone may have connected since.
    while !idle(app) {
        tokio::time::sleep(TICK).await;
    }
    if switches(app) != wanted {
        set(
            &app.state::<Shared>().update_progress,
            super::Progress::Idle,
        );
        return Ok(());
    }
    finish(app, version, &update, &bytes).map(|_| ())
}

pub fn failed(app: &AppHandle, version: &Version, error: &UpdateError) {
    crate::crash::note(&format!("update to {version}: {error}"));
    set(
        &app.state::<Shared>().update_progress,
        super::Progress::Failed,
    );
    changed(app);
}

fn begin(app: &AppHandle) -> bool {
    let started = with(
        &app.state::<Shared>().update_progress,
        super::Progress::start,
    );
    if started {
        crate::crash::note("update: download started");
        changed(app);
    }
    started
}

fn changed(app: &AppHandle) {
    let _ = app.emit(CHANGED, ());
}

/// Asks for the manifest of exactly this version: nothing from the network picks another one.
async fn download(app: &AppHandle, version: &Version) -> Result<(Update, Vec<u8>), UpdateError> {
    let address = release::manifest(version);
    let manifest = tauri::Url::parse(&address).map_err(|_| UpdateError::Address(address))?;
    let offer = app
        .updater_builder()
        .endpoints(vec![manifest])?
        .build()?
        .check()
        .await?;
    let update = match offer {
        Some(u) if u.version == version.to_string() => u,
        other => {
            return Err(UpdateError::NotOffered {
                wanted: version.clone(),
                offered: other.map(|u| u.version),
            });
        }
    };
    let handle = app.clone();
    let bytes = update
        .download(
            move |chunk, total| {
                with(&handle.state::<Shared>().update_progress, |p| {
                    p.advance(chunk, total);
                });
            },
            || {},
        )
        .await?;
    Ok((update, bytes))
}

fn finish(
    app: &AppHandle,
    version: &Version,
    update: &Update,
    bytes: &[u8],
) -> Result<std::convert::Infallible, UpdateError> {
    let shared = app.state::<Shared>();
    set(&shared.update_progress, super::Progress::Installing);
    changed(app);
    // Saved first: if the new build still reports the old number, it must not install itself again.
    let mut memory = Memory::load(&shared.update_memory);
    memory.attempted = Some(version.clone());
    memory.save(&shared.update_memory)?;
    crate::crash::note(&format!("update: installing {version}"));
    // On Windows the installer takes over and this process ends inside `install`.
    crate::bootstrap::ended();
    if let Err(e) = update.install(bytes) {
        crate::bootstrap::began();
        return Err(e.into());
    }
    app.restart()
}
