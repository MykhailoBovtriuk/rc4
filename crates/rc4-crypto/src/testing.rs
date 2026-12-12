//! Fixed-key handshakes for checking against published test vectors. Never use outside tests:
//! a fixed ephemeral key breaks forward secrecy.

use crate::handshake::{Handshake, builder};
use crate::{CryptoError, StaticKeypair};

#[derive(Debug, Clone, Copy)]
pub enum Role {
    Initiator,
    Responder,
}

pub fn handshake_with_fixed_keys(
    params: &str,
    role: Role,
    prologue: &[u8],
    static_private: [u8; 32],
    ephemeral_private: [u8; 32],
    remote_static: Option<[u8; 32]>,
) -> Result<Handshake, CryptoError> {
    let s = StaticKeypair::from_private(static_private);
    let b = builder(params, prologue, s.private_bytes(), remote_static.as_ref())?
        .fixed_ephemeral_key_for_testing_only(&ephemeral_private);
    let state = match role {
        Role::Initiator => b.build_initiator()?,
        Role::Responder => b.build_responder()?,
    };
    Ok(Handshake::from_state(state))
}
