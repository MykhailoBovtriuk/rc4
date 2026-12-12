use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use blake2::{Blake2s256, Digest};
use curve25519_dalek::MontgomeryPoint;
use zeroize::Zeroizing;

const FINGERPRINT_BYTES: usize = 10;

pub struct StaticKeypair {
    pub public: [u8; 32],
    private: Zeroizing<[u8; 32]>,
}

impl StaticKeypair {
    pub fn generate() -> Self {
        let keypair = snow::Builder::new(crate::XX_PARAMS.parse().expect("valid params"))
            .generate_keypair()
            .expect("the default resolver supports 25519");
        let mut private = Zeroizing::new([0u8; 32]);
        private.copy_from_slice(&keypair.private);
        Self::from_private(*private)
    }

    pub fn from_private(bytes: [u8; 32]) -> Self {
        let public = MontgomeryPoint::mul_base_clamped(bytes).to_bytes();
        Self {
            public,
            private: Zeroizing::new(bytes),
        }
    }

    pub fn private_bytes(&self) -> &[u8; 32] {
        &self.private
    }
}

impl std::fmt::Debug for StaticKeypair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StaticKeypair")
            .field("fingerprint", &fingerprint(&self.public))
            .finish_non_exhaustive()
    }
}

pub fn fingerprint(public: &[u8; 32]) -> String {
    let digest = Blake2s256::digest(public);
    URL_SAFE_NO_PAD.encode(&digest[..FINGERPRINT_BYTES])
}
