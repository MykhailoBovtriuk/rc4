#![cfg(target_os = "macos")]
#![allow(clippy::unwrap_used)]

use rc4_platform_macos::capabilities_for;
use rc4_platform_macos::chords::{CMD, CTRL, Chord, FN, SHIFT, chord_for};
use rc4_platform_macos::hotkeys::SpaceHotkeys;
use rc4_platform_macos::kind::app_kind;
use rc4_platform_macos::nowplaying::parse_now_playing;
use rc4_proto::{Action, AppKind};
use serde_json::json;

#[test]
fn chords_match_the_mac_shortcuts() {
    assert_eq!(
        chord_for(&Action::WindowFullscreen),
        Some(Chord::new(3, CTRL | CMD))
    );
    assert_eq!(
        chord_for(&Action::EditRedo),
        Some(Chord::new(6, SHIFT | CMD))
    );
    assert_eq!(
        chord_for(&Action::BrowserTabPrev),
        Some(Chord::new(48, CTRL | SHIFT))
    );
    assert_eq!(chord_for(&Action::PointerMove { dx: 1.0, dy: 0.0 }), None);
}

fn entry(enabled: bool, key: u64, mods: u64) -> serde_json::Value {
    json!({"enabled": enabled, "value": {"parameters": [65535, key, mods], "type": "standard"}})
}

#[test]
fn space_hotkeys_follow_the_preferences() {
    let prefs = json!({"AppleSymbolicHotKeys": {
        "79": entry(true, 123, 8_650_752),
        "81": entry(false, 124, 8_650_752),
        "118": entry(true, 18, 262_144),
    }});
    let h = SpaceHotkeys::parse(&prefs);
    assert_eq!(h.left, Some(Chord::new(123, CTRL | FN)));
    assert_eq!(h.right, None);
    assert_eq!(h.goto[0], Some(Chord::new(18, CTRL)));
    assert_eq!(h.goto[1], None);
}

#[test]
fn missing_entries_fall_back_to_the_macos_defaults() {
    let h = SpaceHotkeys::parse(&json!({"AppleSymbolicHotKeys": {}}));
    assert_eq!(h.left, Some(Chord::new(123, CTRL | FN)));
    assert_eq!(h.right, Some(Chord::new(124, CTRL | FN)));
    assert!(h.goto.iter().all(Option::is_none));
}

#[test]
fn arrows_are_always_offered_goto_needs_its_shortcuts() {
    let h = SpaceHotkeys {
        left: None,
        ..SpaceHotkeys::default()
    };
    let caps = capabilities_for(&h);
    assert!(caps.contains(&"desktop.prev"));
    assert!(caps.contains(&"desktop.next"));
    assert!(!caps.contains(&"desktop.goto"));
    assert!(!caps.contains(&"session.forget"));
    assert!(!caps.contains(&"power.lock"));
    assert!(!caps.contains(&"power.sleep"));
    assert!(caps.contains(&"power.screenOff"));
    assert!(caps.contains(&"desktop.overview"));
}

#[test]
fn app_kinds() {
    assert_eq!(app_kind("com.spotify.client"), AppKind::Player);
    assert_eq!(app_kind("com.apple.Music"), AppKind::Player);
    assert_eq!(app_kind("com.apple.Safari"), AppKind::Browser);
    assert_eq!(app_kind("company.thebrowser.Browser"), AppKind::Browser);
    assert_eq!(app_kind("com.apple.finder"), AppKind::Generic);
}

#[test]
fn now_playing_output_is_parsed() {
    let np = parse_now_playing("playing\tSong\tArtist\t12,5\n").unwrap();
    assert!(np.playing);
    assert_eq!(np.title.as_deref(), Some("Song"));
    assert_eq!(np.artist.as_deref(), Some("Artist"));
    assert_eq!(np.position_ms, Some(12_500));
    assert!(!parse_now_playing("paused\tSong\t\t0").unwrap().playing);
    assert_eq!(parse_now_playing("stopped"), None);
    assert_eq!(parse_now_playing(""), None);
}
