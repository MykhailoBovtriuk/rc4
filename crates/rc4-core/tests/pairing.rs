#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use rc4_core::clock::TestClock;
use rc4_core::pairing::{OFFER_TTL_MS, PairingError, PairingManager};

fn manager() -> (Arc<TestClock>, PairingManager) {
    let clock = Arc::new(TestClock::new(1_000_000));
    (clock.clone(), PairingManager::new(clock))
}

#[test]
fn offer_token_is_16_bytes_as_22_char_base64url() {
    let (_, m) = manager();
    let offer = m.create_offer();
    assert_eq!(offer.token_b64.len(), 22);
    assert_eq!(
        rc4_core::b64::decode(&offer.token_b64).unwrap(),
        offer.token
    );
    assert_eq!(offer.expires_at, 1_000_000 + OFFER_TTL_MS);
    assert_ne!(m.create_offer().token, offer.token);
}

#[test]
fn redeem_within_lifetime_then_never_again() {
    let (clock, m) = manager();
    let offer = m.create_offer();
    clock.advance(OFFER_TTL_MS);
    let id = m.redeem(&offer.token).unwrap();
    assert_eq!(id, offer.id);
    assert_eq!(m.redeem(&offer.token), Err(PairingError::Used));
}

#[test]
fn offer_expires_one_ms_after_its_lifetime() {
    let (clock, m) = manager();
    let offer = m.create_offer();
    clock.advance(OFFER_TTL_MS + 1);
    assert_eq!(m.redeem(&offer.token), Err(PairingError::Expired));
    assert!(m.active_offer().is_none());
}

#[test]
fn unknown_token_is_rejected() {
    let (_, m) = manager();
    m.create_offer();
    assert_eq!(m.redeem(&[7u8; 16]), Err(PairingError::Unknown));
    assert_eq!(m.redeem(b"short"), Err(PairingError::Unknown));
}

#[test]
fn five_failures_burn_the_live_offer_but_not_a_later_one() {
    let (_, m) = manager();
    let first = m.create_offer();
    for _ in 0..5 {
        assert_eq!(m.redeem(&[7u8; 16]), Err(PairingError::Unknown));
    }
    assert_eq!(m.redeem(&first.token), Err(PairingError::TooManyAttempts));
    let second = m.create_offer();
    assert!(m.redeem(&second.token).is_ok());
}

#[test]
fn four_failures_do_not_burn() {
    let (_, m) = manager();
    let offer = m.create_offer();
    for _ in 0..4 {
        let _ = m.redeem(&[7u8; 16]);
    }
    assert!(m.redeem(&offer.token).is_ok());
}

#[test]
fn two_offers_are_redeemed_independently() {
    let (_, m) = manager();
    let a = m.create_offer();
    let b = m.create_offer();
    assert_eq!(m.redeem(&b.token).unwrap(), b.id);
    assert_eq!(m.redeem(&a.token).unwrap(), a.id);
    assert_eq!(m.redeem(&a.token), Err(PairingError::Used));
}

#[test]
fn active_offer_is_the_newest_live_one() {
    let (clock, m) = manager();
    let a = m.create_offer();
    clock.advance(10);
    let b = m.create_offer();
    assert_eq!(m.active_offer().unwrap().id, b.id);
    m.redeem(&b.token).unwrap();
    assert_eq!(m.active_offer().unwrap().id, a.id);
}
