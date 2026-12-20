#![cfg(target_os = "macos")]
#![allow(clippy::unwrap_used)]
//! Touch the real system: `cargo test -p rc4-platform-macos -- --ignored`.

use rc4_platform::{Platform, PlatformError};
use rc4_platform_macos::MacPlatform;
use rc4_proto::{Action, StatePush};

fn volume(p: &MacPlatform) -> f64 {
    p.snapshot()
        .into_iter()
        .find_map(|s| match s {
            StatePush::Volume(v) => Some(v.level),
            _ => None,
        })
        .unwrap()
}

#[test]
#[ignore = "changes the system volume"]
fn volume_round_trip() {
    let p = MacPlatform::new();
    let before = volume(&p);
    p.execute(&Action::VolumeSet { level: 0.25 }).unwrap();
    assert!((volume(&p) - 0.25).abs() < 0.02);
    p.execute(&Action::VolumeSet { level: before }).unwrap();
}

fn brightness(p: &MacPlatform) -> Option<f64> {
    p.snapshot()
        .into_iter()
        .find_map(|s| match s {
            StatePush::Brightness(b) => Some(b.map(|b| b.level)),
            _ => None,
        })
        .expect("brightness is always published, null when unavailable")
}

#[test]
#[ignore = "changes the built-in screen's brightness"]
fn brightness_round_trip() {
    let p = MacPlatform::new();
    let before = brightness(&p).expect("this Mac has an open built-in screen");
    p.execute(&Action::BrightnessSet { level: 0.4 }).unwrap();
    assert!((brightness(&p).unwrap() - 0.4).abs() < 0.02);
    p.execute(&Action::BrightnessSet { level: before }).unwrap();
    assert!((brightness(&p).unwrap() - before).abs() < 0.02);
}

#[test]
#[ignore = "reads the running apps"]
fn finder_is_listed_with_an_icon() {
    let p = MacPlatform::new();
    let apps = p
        .snapshot()
        .into_iter()
        .find_map(|s| match s {
            StatePush::Apps(a) => Some(a),
            _ => None,
        })
        .unwrap();
    assert!(apps.iter().any(|a| a.app_id == "com.apple.finder"));
    let png = p.icon_png("com.apple.finder").unwrap();
    assert_eq!(&png[..4], &[0x89, b'P', b'N', b'G']);
}

#[test]
#[ignore = "needs a known Accessibility state"]
fn input_reports_missing_accessibility() {
    let p = MacPlatform::new();
    let r = p.execute(&Action::PointerMove { dx: 1.0, dy: 0.0 });
    if MacPlatform::accessibility_trusted() {
        assert!(r.is_ok());
    } else {
        assert!(matches!(r, Err(PlatformError::Permission(ref p)) if p == "accessibility"));
    }
}

#[test]
#[ignore = "reads the running apps"]
fn activating_an_unknown_app_is_an_error() {
    let p = MacPlatform::new();
    let r = p.execute(&Action::AppActivate {
        app_id: "com.example.not-running".into(),
    });
    assert!(matches!(r, Err(PlatformError::Internal(_))));
}

#[test]
#[ignore = "presses Ctrl+Tab in the frontmost app; needs Accessibility"]
fn a_chord_leaves_no_modifier_held() {
    use objc2_core_graphics::{CGEventSource, CGEventSourceStateID};
    const MODIFIERS: u64 = 0x001F_0000;
    let p = MacPlatform::new();
    p.execute(&Action::BrowserTabNext).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(200));
    let flags = CGEventSource::flags_state(CGEventSourceStateID::HIDSystemState);
    assert_eq!(flags.0 & MODIFIERS, 0, "flags {:#x}", flags.0);
}

#[test]
#[ignore = "reads the menus of running apps; needs Accessibility"]
fn finder_menu_has_undo_and_find() {
    use objc2_app_kit::NSRunningApplication;
    use objc2_foundation::NSString;
    let finder = NSRunningApplication::runningApplicationsWithBundleIdentifier(
        &NSString::from_str("com.apple.finder"),
    );
    let pid = finder.iter().next().unwrap().processIdentifier();
    let actions = rc4_platform_macos::menu::edit_actions(pid).unwrap();
    assert!(actions.contains(&"edit.undo".to_string()), "{actions:?}");
    assert!(actions.contains(&"edit.find".to_string()), "{actions:?}");
    assert!(!actions.contains(&"edit.save".to_string()), "{actions:?}");
}
