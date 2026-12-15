#![forbid(unsafe_code)]

mod code;
mod error;
mod handshake;
mod keys;
#[cfg(feature = "test-vectors")]
pub mod testing;
mod transport;

pub use code::pairing_code;
pub use error::CryptoError;
pub use handshake::{Handshake, Pattern};
pub use keys::{StaticKeypair, fingerprint};
pub use transport::Transport;

pub const PROLOGUE: &[u8] = b"rc4/1";
pub const XX_PARAMS: &str = "Noise_XX_25519_ChaChaPoly_BLAKE2s";
pub const IK_PARAMS: &str = "Noise_IK_25519_ChaChaPoly_BLAKE2s";
