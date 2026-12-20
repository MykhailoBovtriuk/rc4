#![allow(clippy::unwrap_used)]
use rc4_platform::fake::FakePlatform;
use rc4_platform::{Platform, PlatformError, to_error_code};
use rc4_proto::{
    Action, ActiveApp, AppInfo, AppKind, BrightnessState, ErrorCode, PowerState, StatePush,
    VolumeState,
};

fn volume(p: &FakePlatform) -> VolumeState {
    p.snapshot()
        .into_iter()
        .find_map(|s| match s {
            StatePush::Volume(v) => Some(v),
            _ => None,
        })
        .expect("fake reports volume")
}

#[test]
fn records_executed_actions_and_reports_capabilities() {
    let p = FakePlatform::new(vec!["media.next", "edit.undo"]);
    assert_eq!(p.capabilities(), vec!["media.next", "edit.undo"]);
    p.execute(&Action::MediaNext).unwrap();
    p.execute(&Action::EditUndo).unwrap();
    assert_eq!(p.executed(), vec![Action::MediaNext, Action::EditUndo]);
}

#[test]
fn fail_next_fails_exactly_one_call() {
    let p = FakePlatform::new(vec![]);
    p.fail_next(PlatformError::Busy);
    assert!(matches!(
        p.execute(&Action::MediaNext),
        Err(PlatformError::Busy)
    ));
    assert!(p.execute(&Action::MediaNext).is_ok());
    assert_eq!(p.executed(), vec![Action::MediaNext]);
}

#[tokio::test]
async fn volume_step_updates_level_and_pushes_state() {
    let p = FakePlatform::new(vec![]);
    let mut rx = p.subscribe();
    assert!((volume(&p).level - 0.30).abs() < 1e-9);

    p.execute(&Action::VolumeStep { delta: 0.05 }).unwrap();
    let pushed = rx.recv().await.unwrap();
    let StatePush::Volume(v) = pushed else {
        panic!("expected a volume push, got {pushed:?}")
    };
    assert!((v.level - 0.35).abs() < 1e-9);
    assert!((volume(&p).level - 0.35).abs() < 1e-9);
}

#[test]
fn volume_is_clamped() {
    let p = FakePlatform::new(vec![]);
    p.execute(&Action::VolumeStep { delta: 1.0 }).unwrap();
    assert_eq!(volume(&p).level, 1.0);
    p.execute(&Action::VolumeStep { delta: -1.0 }).unwrap();
    p.execute(&Action::VolumeStep { delta: -1.0 }).unwrap();
    assert_eq!(volume(&p).level, 0.0);
    p.execute(&Action::VolumeMute { muted: true }).unwrap();
    assert!(volume(&p).muted);
}

#[tokio::test]
async fn brightness_set_pushes_the_new_level() {
    let p = FakePlatform::new(vec![]);
    let mut rx = p.subscribe();
    p.execute(&Action::BrightnessSet { level: 0.6 }).unwrap();
    let pushed = rx.recv().await.unwrap();
    assert_eq!(
        pushed,
        StatePush::Brightness(Some(BrightnessState { level: 0.6 }))
    );
    assert!(p.snapshot().contains(&pushed));
}

#[tokio::test]
async fn push_broadcasts_and_replaces_the_snapshot_entry() {
    let p = FakePlatform::new(vec![]);
    let mut rx = p.subscribe();
    let state = StatePush::Volume(VolumeState {
        level: 0.9,
        muted: false,
    });
    p.push(state.clone());
    assert_eq!(rx.recv().await.unwrap(), state);
    assert_eq!(p.snapshot(), vec![state]);
}

#[test]
fn errors_map_to_wire_codes() {
    assert_eq!(
        to_error_code(&PlatformError::Permission("a11y".into())),
        ErrorCode::Permission
    );
    assert_eq!(
        to_error_code(&PlatformError::Unsupported),
        ErrorCode::Unsupported
    );
    assert_eq!(to_error_code(&PlatformError::Busy), ErrorCode::Busy);
    assert_eq!(
        to_error_code(&PlatformError::Internal("x".into())),
        ErrorCode::Internal
    );
}

fn app(id: &str, name: &str, kind: AppKind, active: bool) -> AppInfo {
    AppInfo {
        app_id: id.into(),
        name: name.into(),
        icon_url: None,
        active,
        kind,
    }
}

#[tokio::test]
async fn activate_known_app_pushes_active_app_and_moves_active_flag() {
    let p = FakePlatform::new(vec![]);
    p.push(StatePush::Apps(vec![
        app("com.spotify.client", "Spotify", AppKind::Player, true),
        app("com.apple.Safari", "Safari", AppKind::Browser, false),
    ]));
    let mut rx = p.subscribe();
    p.execute(&Action::AppActivate {
        app_id: "com.apple.Safari".into(),
    })
    .unwrap();
    let expected = ActiveApp {
        app_id: "com.apple.Safari".into(),
        name: "Safari".into(),
        kind: AppKind::Browser,
        actions: None,
    };
    let pushed = [rx.recv().await.unwrap(), rx.recv().await.unwrap()];
    assert!(pushed.contains(&StatePush::ActiveApp(expected.clone())));
    assert!(p.snapshot().contains(&StatePush::ActiveApp(expected)));
    let apps = p
        .snapshot()
        .into_iter()
        .find_map(|s| match s {
            StatePush::Apps(a) => Some(a),
            _ => None,
        })
        .unwrap();
    assert!(
        apps.iter()
            .any(|a| a.app_id == "com.apple.Safari" && a.active)
    );
    assert!(
        apps.iter()
            .any(|a| a.app_id == "com.spotify.client" && !a.active)
    );
}

#[test]
fn activate_unknown_app_pushes_nothing() {
    let p = FakePlatform::new(vec![]);
    let mut rx = p.subscribe();
    p.execute(&Action::AppActivate { app_id: "x".into() })
        .unwrap();
    assert!(rx.try_recv().is_err());
}

#[tokio::test]
async fn screen_off_and_wake_report_the_screen() {
    let p = FakePlatform::new(vec!["power.screenOff", "power.wake"]);
    let mut rx = p.subscribe();
    p.execute(&Action::PowerScreenOff).unwrap();
    assert_eq!(
        rx.recv().await.unwrap(),
        StatePush::Power(PowerState {
            locked: false,
            screen_on: false
        })
    );
    p.execute(&Action::PowerWake).unwrap();
    assert_eq!(
        rx.recv().await.unwrap(),
        StatePush::Power(PowerState {
            locked: false,
            screen_on: true
        })
    );
}
