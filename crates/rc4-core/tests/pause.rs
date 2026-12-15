#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use rc4_core::pause::PausablePlatform;
use rc4_platform::fake::FakePlatform;
use rc4_platform::{Platform, PlatformError};
use rc4_proto::Action;

fn wrapped() -> (Arc<FakePlatform>, PausablePlatform) {
    let fake = Arc::new(FakePlatform::new(vec!["volume.step", "pointer.scroll"]));
    let p = PausablePlatform::new(fake.clone());
    (fake, p)
}

#[test]
fn paused_platform_refuses_with_paused_permission() {
    let (fake, p) = wrapped();
    p.set_paused(true);
    assert!(p.paused());
    let err = p.execute(&Action::VolumeStep { delta: 0.1 }).unwrap_err();
    assert_eq!(err, PlatformError::Permission("paused".into()));
    assert_eq!(fake.executed(), [] as [rc4_proto::Action; 0]);
    p.set_paused(false);
    p.execute(&Action::VolumeStep { delta: 0.1 }).unwrap();
    assert_eq!(fake.executed(), vec![Action::VolumeStep { delta: 0.1 }]);
}

#[test]
fn natural_scroll_off_flips_scroll() {
    let (fake, p) = wrapped();
    p.execute(&Action::PointerScroll { dx: 3.0, dy: 4.0 })
        .unwrap();
    p.set_natural_scroll(false);
    p.execute(&Action::PointerScroll { dx: 3.0, dy: 4.0 })
        .unwrap();
    assert_eq!(
        fake.executed(),
        vec![
            Action::PointerScroll { dx: 3.0, dy: 4.0 },
            Action::PointerScroll { dx: -3.0, dy: -4.0 },
        ]
    );
}

#[test]
fn passes_capabilities_and_snapshot_through() {
    let (fake, p) = wrapped();
    assert_eq!(p.capabilities(), vec!["volume.step", "pointer.scroll"]);
    assert_eq!(p.snapshot(), fake.snapshot());
}
