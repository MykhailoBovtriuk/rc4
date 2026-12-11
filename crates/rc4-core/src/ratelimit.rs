use std::sync::Arc;

use crate::clock::Clock;

pub const POINTER_PER_SEC: u32 = 200;
pub const OTHER_PER_SEC: u32 = 20;

struct Bucket {
    capacity: f64,
    tokens: f64,
    last_ms: u64,
}

impl Bucket {
    fn new(per_sec: u32, now: u64) -> Self {
        Self {
            capacity: f64::from(per_sec),
            tokens: f64::from(per_sec),
            last_ms: now,
        }
    }

    fn take(&mut self, now: u64) -> bool {
        let elapsed = now.saturating_sub(self.last_ms) as f64 / 1000.0;
        self.tokens = (self.tokens + elapsed * self.capacity).min(self.capacity);
        self.last_ms = now;
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// One per session: `pointer.*` has its own, larger bucket so a trackpad stream cannot starve
/// button presses.
pub struct RateLimiter {
    clock: Arc<dyn Clock>,
    pointer: Bucket,
    other: Bucket,
}

impl RateLimiter {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        let now = clock.now_ms();
        Self {
            pointer: Bucket::new(POINTER_PER_SEC, now),
            other: Bucket::new(OTHER_PER_SEC, now),
            clock,
        }
    }

    pub fn allow(&mut self, action_name: &str) -> bool {
        let now = self.clock.now_ms();
        if action_name.starts_with("pointer.") {
            self.pointer.take(now)
        } else {
            self.other.take(now)
        }
    }
}
