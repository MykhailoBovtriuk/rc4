use rc4_proto::MAX_MESSAGE_BYTES;
use snow::TransportState;

use crate::CryptoError;
use crate::handshake::NOISE_MAX;

pub struct Transport {
    state: TransportState,
}

impl Transport {
    pub(crate) fn new(state: TransportState) -> Self {
        Self { state }
    }

    pub fn encrypt(&mut self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if plaintext.len() > MAX_MESSAGE_BYTES {
            return Err(CryptoError::TooLarge);
        }
        let mut buf = vec![0u8; NOISE_MAX];
        let n = self.state.write_message(plaintext, &mut buf)?;
        buf.truncate(n);
        Ok(buf)
    }

    pub fn decrypt(&mut self, msg: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if msg.len() > NOISE_MAX {
            return Err(CryptoError::Decrypt);
        }
        let mut buf = vec![0u8; NOISE_MAX];
        let n = self
            .state
            .read_message(msg, &mut buf)
            .map_err(|_| CryptoError::Decrypt)?;
        buf.truncate(n);
        Ok(buf)
    }
}
