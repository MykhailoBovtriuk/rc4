use std::sync::{Arc, Mutex};

use subtle::ConstantTimeEq;

use crate::b64;
use crate::clock::Clock;

pub const OFFER_TTL_MS: u64 = 120_000;
pub const MAX_FAILED_ATTEMPTS: u32 = 5;
const TOKEN_BYTES: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OfferId(u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub id: OfferId,
    pub token: [u8; TOKEN_BYTES],
    pub token_b64: String,
    pub expires_at: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PairingError {
    #[error("unknown pairing token")]
    Unknown,
    #[error("pairing token expired")]
    Expired,
    #[error("pairing token already used")]
    Used,
    #[error("pairing token burned after too many failed attempts")]
    TooManyAttempts,
}

struct Slot {
    offer: Offer,
    used: bool,
    failures: u32,
}

impl Slot {
    fn live(&self, now: u64) -> bool {
        !self.used && self.failures < MAX_FAILED_ATTEMPTS && now <= self.offer.expires_at
    }
}

/// Several offers may be live at once, one per open QR window. A token that matches no offer
/// cannot be attributed to one, so it counts as a failed attempt against every offer live at
/// that moment; offers created later start clean.
pub struct PairingManager {
    clock: Arc<dyn Clock>,
    inner: Mutex<Inner>,
}

struct Inner {
    next_id: u64,
    slots: Vec<Slot>,
}

impl PairingManager {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            inner: Mutex::new(Inner {
                next_id: 1,
                slots: Vec::new(),
            }),
        }
    }

    pub fn create_offer(&self) -> Offer {
        let now = self.clock.now_ms();
        let mut token = [0u8; TOKEN_BYTES];
        getrandom::fill(&mut token).expect("the OS random source is available");
        let mut inner = self.lock();
        inner
            .slots
            .retain(|s| now <= s.offer.expires_at.saturating_add(OFFER_TTL_MS));
        let offer = Offer {
            id: OfferId(inner.next_id),
            token,
            token_b64: b64::encode(&token),
            expires_at: now + OFFER_TTL_MS,
        };
        inner.next_id += 1;
        inner.slots.push(Slot {
            offer: offer.clone(),
            used: false,
            failures: 0,
        });
        offer
    }

    pub fn redeem(&self, token: &[u8]) -> Result<OfferId, PairingError> {
        let now = self.clock.now_ms();
        let mut inner = self.lock();
        let mut matched = None;
        for (i, slot) in inner.slots.iter().enumerate() {
            if token.len() == TOKEN_BYTES && bool::from(slot.offer.token.ct_eq(token)) {
                matched = Some(i);
            }
        }
        let Some(i) = matched else {
            for slot in inner.slots.iter_mut().filter(|s| s.live(now)) {
                slot.failures += 1;
            }
            return Err(PairingError::Unknown);
        };
        let slot = &mut inner.slots[i];
        if slot.used {
            return Err(PairingError::Used);
        }
        if slot.failures >= MAX_FAILED_ATTEMPTS {
            return Err(PairingError::TooManyAttempts);
        }
        if now > slot.offer.expires_at {
            return Err(PairingError::Expired);
        }
        slot.used = true;
        Ok(slot.offer.id)
    }

    pub fn active_offer(&self) -> Option<Offer> {
        let now = self.clock.now_ms();
        self.lock()
            .slots
            .iter()
            .rev()
            .find(|s| s.live(now))
            .map(|s| s.offer.clone())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
