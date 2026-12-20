#![allow(clippy::unwrap_used)]
use rc4_proto::{
    ActiveApp, AppKind, BrightnessState, DesktopState, Language, Outgoing, StatePush, Theme,
    VolumeState,
};

#[test]
fn active_app_json() {
    let msg = Outgoing::State(StatePush::ActiveApp(ActiveApp {
        app_id: "com.spotify.client".into(),
        name: "Spotify".into(),
        kind: AppKind::Player,
        actions: None,
    }));
    assert_eq!(
        msg.to_json(),
        r#"{"v":1,"type":"state","key":"activeApp","value":{"appId":"com.spotify.client","name":"Spotify","kind":"player"}}"#
    );
}

#[test]
fn active_app_lists_menu_actions() {
    let msg = Outgoing::State(StatePush::ActiveApp(ActiveApp {
        app_id: "com.apple.Terminal".into(),
        name: "Terminal".into(),
        kind: AppKind::Generic,
        actions: Some(vec!["edit.find".into()]),
    }));
    assert_eq!(
        msg.to_json(),
        r#"{"v":1,"type":"state","key":"activeApp","value":{"appId":"com.apple.Terminal","name":"Terminal","kind":"generic","actions":["edit.find"]}}"#
    );
}

#[test]
fn volume_json() {
    let msg = Outgoing::State(StatePush::Volume(VolumeState {
        level: 0.25,
        muted: false,
    }));
    assert_eq!(
        msg.to_json(),
        r#"{"v":1,"type":"state","key":"volume","value":{"level":0.25,"muted":false}}"#
    );
}

#[test]
fn brightness_json() {
    let msg = Outgoing::State(StatePush::Brightness(Some(BrightnessState { level: 0.7 })));
    assert_eq!(
        msg.to_json(),
        r#"{"v":1,"type":"state","key":"brightness","value":{"level":0.7}}"#
    );
}

#[test]
fn brightness_unavailable_serialises_null() {
    let msg = Outgoing::State(StatePush::Brightness(None));
    assert_eq!(
        msg.to_json(),
        r#"{"v":1,"type":"state","key":"brightness","value":null}"#
    );
    let back: Outgoing = serde_json::from_str(&msg.to_json()).unwrap();
    assert_eq!(back, msg);
}

#[test]
fn desktop_unknown_serialises_null() {
    let msg = Outgoing::State(StatePush::Desktop(DesktopState {
        current: None,
        total: None,
    }));
    assert_eq!(
        msg.to_json(),
        r#"{"v":1,"type":"state","key":"desktop","value":{"current":null,"total":null}}"#
    );
}

#[test]
fn language_json() {
    for (language, tag) in [
        (Language::Uk, "uk"),
        (Language::Nl, "nl"),
        (Language::En, "en"),
    ] {
        let msg = Outgoing::State(StatePush::Language(language));
        assert_eq!(
            msg.to_json(),
            format!(r#"{{"v":1,"type":"state","key":"language","value":"{tag}"}}"#)
        );
    }
}

#[test]
fn an_unknown_language_reads_as_english() {
    assert_eq!(
        serde_json::from_str::<Language>(r#""xx""#).unwrap(),
        Language::En
    );
}

#[test]
fn theme_json() {
    for (theme, tag) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
        let msg = Outgoing::State(StatePush::Theme(theme));
        assert_eq!(
            msg.to_json(),
            format!(r#"{{"v":1,"type":"state","key":"theme","value":"{tag}"}}"#)
        );
    }
    assert_eq!(
        serde_json::from_str::<Theme>(r#""sepia""#).unwrap(),
        Theme::Dark
    );
}

#[test]
fn state_round_trips() {
    let msg = Outgoing::State(StatePush::Volume(VolumeState {
        level: 1.0,
        muted: true,
    }));
    let back: Outgoing = serde_json::from_str(&msg.to_json()).unwrap();
    assert_eq!(back, msg);
}
