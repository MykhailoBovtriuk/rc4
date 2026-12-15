use snow::HandshakeState;

use crate::transport::Transport;
use crate::{CryptoError, IK_PARAMS, PROLOGUE, StaticKeypair, XX_PARAMS};

/// Largest Noise message, fixed by the Noise spec.
pub(crate) const NOISE_MAX: usize = 65_535;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    Xx,
    Ik,
}

impl Pattern {
    fn params(self) -> &'static str {
        match self {
            Self::Xx => XX_PARAMS,
            Self::Ik => IK_PARAMS,
        }
    }
}

pub struct Handshake {
    state: HandshakeState,
}

impl Handshake {
    pub fn initiator(
        pattern: Pattern,
        s: &StaticKeypair,
        remote_static: Option<[u8; 32]>,
    ) -> Result<Self, CryptoError> {
        if pattern == Pattern::Ik && remote_static.is_none() {
            return Err(CryptoError::Snow(
                "IK needs the responder's static key".into(),
            ));
        }
        let state = builder(
            pattern.params(),
            PROLOGUE,
            s.private_bytes(),
            remote_static.as_ref(),
        )?
        .build_initiator()?;
        Ok(Self { state })
    }

    pub fn responder(pattern: Pattern, s: &StaticKeypair) -> Result<Self, CryptoError> {
        let state =
            builder(pattern.params(), PROLOGUE, s.private_bytes(), None)?.build_responder()?;
        Ok(Self { state })
    }

    #[cfg(feature = "test-vectors")]
    pub(crate) fn from_state(state: HandshakeState) -> Self {
        Self { state }
    }

    pub fn write(&mut self, payload: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let mut buf = vec![0u8; NOISE_MAX];
        let n = self.state.write_message(payload, &mut buf)?;
        buf.truncate(n);
        Ok(buf)
    }

    pub fn read(&mut self, msg: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let mut buf = vec![0u8; NOISE_MAX];
        let n = self.state.read_message(msg, &mut buf)?;
        buf.truncate(n);
        Ok(buf)
    }

    pub fn remote_static(&self) -> Option<[u8; 32]> {
        self.state
            .get_remote_static()
            .and_then(|k| k.try_into().ok())
    }

    pub fn is_finished(&self) -> bool {
        self.state.is_handshake_finished()
    }

    pub fn handshake_hash(&self) -> [u8; 32] {
        self.state
            .get_handshake_hash()
            .try_into()
            .expect("BLAKE2s hash is 32 bytes")
    }

    pub fn into_transport(self) -> Result<(Transport, [u8; 32]), CryptoError> {
        if !self.is_finished() {
            return Err(CryptoError::NotFinished);
        }
        let hash = self.handshake_hash();
        Ok((Transport::new(self.state.into_transport_mode()?), hash))
    }
}

pub(crate) fn builder<'a>(
    params: &str,
    prologue: &'a [u8],
    private: &'a [u8; 32],
    remote_static: Option<&'a [u8; 32]>,
) -> Result<snow::Builder<'a>, CryptoError> {
    let mut b = snow::Builder::new(params.parse()?)
        .prologue(prologue)?
        .local_private_key(private)?;
    if let Some(rs) = remote_static {
        b = b.remote_public_key(rs)?;
    }
    Ok(b)
}
