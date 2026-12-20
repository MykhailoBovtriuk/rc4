//! WMI reports and takes the built-in screen's brightness in whole percent.

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the level is clamped to 0..=1 before scaling to 0..=100"
)]
pub fn to_percent(level: f64) -> u8 {
    (level.clamp(0.0, 1.0) * 100.0).round() as u8
}

pub fn from_percent(percent: u8) -> f64 {
    f64::from(percent.min(100)) / 100.0
}
