use std::sync::mpsc;
use std::time::Duration;

use rc4_proto::NowPlaying;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};

use crate::win::com_init;

fn session() -> Option<Session> {
    com_init();
    Manager::RequestAsync()
        .ok()?
        .join()
        .ok()?
        .GetCurrentSession()
        .ok()
}

fn text(s: windows::core::Result<windows::core::HSTRING>) -> Option<String> {
    s.ok().map(|s| s.to_string()).filter(|s| !s.is_empty())
}

/// What Windows shows in its media flyout: any app that uses the system
/// media controls (Spotify, browsers, Media Player).
pub fn now_playing() -> Option<NowPlaying> {
    let session = session()?;
    let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let status = session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()?;
    let position = session
        .GetTimelineProperties()
        .ok()
        .and_then(|t| t.Position().ok())
        .and_then(|d| u64::try_from(d.Duration / 10_000).ok());
    Some(NowPlaying {
        title: text(props.Title()),
        artist: text(props.Artist()),
        art_url: None,
        playing: status == Status::Playing,
        position_ms: position,
    })
}

/// Media apps can be slow to answer; screen off must not wait for them.
pub fn pause_within(limit: Duration) {
    let (done, wait) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(op) = session().and_then(|s| s.TryPauseAsync().ok()) {
            let _ = op.join();
        }
        let _ = done.send(());
    });
    let _ = wait.recv_timeout(limit);
}

pub fn seek(position_ms: u64) -> bool {
    let Ok(ticks) = i64::try_from(position_ms.saturating_mul(10_000)) else {
        return false;
    };
    session()
        .and_then(|s| s.TryChangePlaybackPositionAsync(ticks).ok())
        .and_then(|op| op.join().ok())
        .unwrap_or(false)
}
