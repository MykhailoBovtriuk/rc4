use rc4_proto::{ActiveApp, AppKind, DesktopState, Outgoing, StatePush, VolumeState};

#[test]
fn active_app_json() {
    let msg = Outgoing::State(StatePush::ActiveApp(ActiveApp {
        app_id: "com.spotify.client".into(),
        name: "Spotify".into(),
        kind: AppKind::Player,
    }));
    assert_eq!(
        msg.to_json(),
        r#"{"v":1,"type":"state","key":"activeApp","value":{"appId":"com.spotify.client","name":"Spotify","kind":"player"}}"#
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
fn state_round_trips() {
    let msg = Outgoing::State(StatePush::Volume(VolumeState {
        level: 1.0,
        muted: true,
    }));
    let back: Outgoing = serde_json::from_str(&msg.to_json()).unwrap();
    assert_eq!(back, msg);
}
