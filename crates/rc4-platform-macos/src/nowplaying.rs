use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rc4_proto::NowPlaying;

use crate::kind::{MUSIC, SPOTIFY};

const SCRIPT_TIMEOUT: Duration = Duration::from_millis(1500);

/// `state\ttitle\tartist\tpositionSeconds`, as printed by the scripts below.
pub fn parse_now_playing(out: &str) -> Option<NowPlaying> {
    let mut parts = out.trim_end_matches(['\n', '\r']).split('\t');
    let state = parts.next()?;
    let playing = match state {
        "playing" => true,
        "paused" => false,
        _ => return None,
    };
    let text = |s: Option<&str>| s.filter(|s| !s.is_empty()).map(str::to_string);
    let title = text(parts.next());
    let artist = text(parts.next());
    let position_ms = parts
        .next()
        .and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok())
        .filter(|s| s.is_finite() && *s >= 0.0)
        .map(|s| (s * 1000.0).round() as u64);
    Some(NowPlaying {
        title,
        artist,
        art_url: None,
        playing,
        position_ms,
    })
}

fn script(app: &str) -> String {
    format!(
        "tell application id \"{app}\"\n\
         set s to (player state as text)\n\
         if s is \"stopped\" then return \"stopped\"\n\
         set t to current track\n\
         return s & tab & (name of t) & tab & (artist of t) & tab & (player position as text)\n\
         end tell"
    )
}

/// Only asks apps that are already running: `tell application` would launch them.
pub fn query(running: &[String]) -> Option<NowPlaying> {
    let mut paused = None;
    for app in [SPOTIFY, MUSIC] {
        if !running.iter().any(|r| r == app) {
            continue;
        }
        if let Some(np) = run_osascript(&script(app))
            .as_deref()
            .and_then(parse_now_playing)
        {
            if np.playing {
                return Some(np);
            }
            paused.get_or_insert(np);
        }
    }
    paused
}

pub fn seek(running: &[String], position_ms: u64) -> bool {
    let seconds = position_ms as f64 / 1000.0;
    [SPOTIFY, MUSIC]
        .into_iter()
        .filter(|app| running.iter().any(|r| r == app))
        .any(|app| {
            run_osascript(&format!(
                "tell application id \"{app}\" to set player position to {seconds}"
            ))
            .is_some()
        })
}

pub fn pause(running: &[String]) {
    for app in [SPOTIFY, MUSIC]
        .into_iter()
        .filter(|app| running.iter().any(|r| r == app))
    {
        run_osascript(&format!("tell application id \"{app}\" to pause"));
    }
}

pub fn run_osascript(source: &str) -> Option<String> {
    run_with_timeout(Command::new("/usr/bin/osascript").args(["-e", source]))
}

pub fn run_with_timeout(cmd: &mut Command) -> Option<String> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + SCRIPT_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut out = String::new();
                child.stdout.take()?.read_to_string(&mut out).ok()?;
                return status.success().then_some(out);
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}
