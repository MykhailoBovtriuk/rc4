use std::io;
use std::path::{Path, PathBuf};

use rc4_crypto::StaticKeypair;
use zeroize::Zeroizing;

use crate::fsutil::write_private_atomic;

pub trait KeyStore: Send + Sync {
    fn load_or_create(&self) -> io::Result<StaticKeypair>;
}

/// Plain file with the raw private key, for development and tests. The desktop app keeps the
/// key in the OS keychain instead.
pub struct FileKeyStore {
    path: PathBuf,
}

impl FileKeyStore {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }
}

impl KeyStore for FileKeyStore {
    fn load_or_create(&self) -> io::Result<StaticKeypair> {
        match std::fs::read(&self.path) {
            Ok(bytes) => {
                let bytes = Zeroizing::new(bytes);
                let private: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{} is not a 32-byte key", self.path.display()),
                    )
                })?;
                Ok(StaticKeypair::from_private(private))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let keypair = StaticKeypair::generate();
                write_private_atomic(&self.path, keypair.private_bytes())?;
                Ok(keypair)
            }
            Err(e) => Err(e),
        }
    }
}
