#![allow(clippy::unwrap_used)]
use rc4_proto::{ALL_ACTIONS, Action, ErrorCode};
use serde_json::{Value, json};

fn valid_cases() -> Vec<(&'static str, Option<Value>)> {
    vec![
        ("volume.set", Some(json!({"level": 0.5}))),
        ("volume.step", Some(json!({"delta": -0.05}))),
        ("volume.mute", Some(json!({"muted": true}))),
        ("brightness.set", Some(json!({"level": 0.5}))),
        ("media.playPause", None),
        ("media.next", None),
        ("media.prev", None),
        ("media.seek", Some(json!({"positionMs": 61_000}))),
        ("app.list", None),
        ("app.activate", Some(json!({"appId": "com.spotify.client"}))),
        ("app.quit", Some(json!({"appId": "com.spotify.client"}))),
        ("window.fullscreen", None),
        ("window.minimize", None),
        ("window.new", None),
        ("window.close", None),
        ("edit.undo", None),
        ("edit.redo", None),
        ("edit.find", None),
        ("edit.save", None),
        ("browser.tabNext", None),
        ("browser.tabPrev", None),
        ("browser.tabNew", None),
        ("browser.tabClose", None),
        ("pointer.move", Some(json!({"dx": 2000, "dy": -2000}))),
        ("pointer.scroll", Some(json!({"dx": 0, "dy": 12.5}))),
        ("pointer.click", Some(json!({"button": "left", "count": 2}))),
        ("pointer.down", Some(json!({"button": "left"}))),
        ("pointer.up", Some(json!({"button": "middle"}))),
        ("desktop.next", None),
        ("desktop.prev", None),
        ("desktop.overview", None),
        ("desktop.showDesktop", None),
        ("desktop.goto", Some(json!({"index": 16}))),
        ("display.list", None),
        ("power.wake", None),
        ("power.screenOff", None),
        ("power.lock", None),
        ("power.sleep", Some(json!({"confirm": true}))),
        ("session.forget", None),
    ]
}

#[test]
fn parse_valid_cases() {
    for (name, args) in valid_cases() {
        let action =
            Action::parse(name, args.clone()).unwrap_or_else(|e| panic!("{name} {args:?}: {e:?}"));
        assert_eq!(action.name(), name);
    }
}

#[test]
fn parse_edge_values() {
    assert_eq!(
        Action::parse("volume.set", Some(json!({"level": 0}))),
        Ok(Action::VolumeSet { level: 0.0 })
    );
    assert_eq!(
        Action::parse("volume.set", Some(json!({"level": 1}))),
        Ok(Action::VolumeSet { level: 1.0 })
    );
    assert_eq!(
        Action::parse("volume.step", Some(json!({"delta": -1}))),
        Ok(Action::VolumeStep { delta: -1.0 })
    );
    assert_eq!(
        Action::parse("volume.step", Some(json!({"delta": 1}))),
        Ok(Action::VolumeStep { delta: 1.0 })
    );
}

#[test]
fn parse_invalid_cases() {
    let cases: Vec<(&str, Option<Value>)> = vec![
        ("volume.set", Some(json!({"level": 1.000_000_1}))),
        ("volume.set", Some(json!({"level": "0.5"}))),
        ("volume.set", Some(json!({"level": "NaN"}))),
        ("volume.step", Some(json!({"delta": 0}))),
        ("volume.step", Some(json!({"delta": 1.5}))),
        ("brightness.set", Some(json!({"level": -0.1}))),
        ("brightness.set", Some(json!({"level": 1.5}))),
        ("brightness.set", None),
        ("pointer.click", Some(json!({"button": "left", "count": 3}))),
        ("pointer.click", Some(json!({"button": "side", "count": 1}))),
        ("pointer.move", Some(json!({"dx": 2000.5, "dy": 0}))),
        ("desktop.goto", Some(json!({"index": 0}))),
        ("desktop.goto", Some(json!({"index": 17}))),
        ("power.sleep", Some(json!({"confirm": false}))),
        ("app.activate", Some(json!({"appId": ""}))),
        ("app.activate", Some(json!({"appId": "a".repeat(513)}))),
        ("media.seek", Some(json!({"positionMs": 86_400_001u64}))),
        ("volume.set", None),
    ];
    for (name, args) in cases {
        let err =
            Action::parse(name, args.clone()).expect_err(&format!("{name} {args:?} must fail"));
        assert_eq!(err.0, ErrorCode::InvalidArgs, "{name} {args:?}");
    }
}

#[test]
fn unknown_action() {
    let err = Action::parse("teleport.now", None).unwrap_err();
    assert_eq!(err.0, ErrorCode::Unsupported);
}

#[test]
fn all_actions_round_trip() {
    assert_eq!(ALL_ACTIONS.len(), 39);
    let cases = valid_cases();
    assert_eq!(cases.len(), ALL_ACTIONS.len());
    for (wire, (name, args)) in ALL_ACTIONS.iter().zip(cases) {
        assert_eq!(*wire, name, "ALL_ACTIONS order");
        assert_eq!(Action::parse(name, args).unwrap().name(), *wire);
    }
}

#[test]
fn ack_and_danger_flags() {
    for (name, args) in valid_cases() {
        let action = Action::parse(name, args).unwrap();
        assert_eq!(action.needs_ack(), !name.starts_with("pointer."), "{name}");
        let dangerous = matches!(
            name,
            "power.sleep" | "app.quit" | "window.close" | "session.forget"
        );
        assert_eq!(action.is_dangerous(), dangerous, "{name}");
    }
}
