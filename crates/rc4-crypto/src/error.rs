#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("noise: {0}")]
    Snow(String),
    #[error("message is larger than the protocol allows")]
    TooLarge,
    #[error("handshake is not finished")]
    NotFinished,
    #[error("message failed to decrypt")]
    Decrypt,
}

impl From<snow::Error> for CryptoError {
    fn from(e: snow::Error) -> Self {
        Self::Snow(e.to_string())
    }
}
