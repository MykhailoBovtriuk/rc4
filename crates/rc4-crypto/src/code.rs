use blake2::{Blake2s256, Digest};

const DOMAIN: &[u8] = b"rc4-pairing-code-v1";

pub fn pairing_code(handshake_hash: &[u8]) -> String {
    let digest = Blake2s256::new()
        .chain_update(handshake_hash)
        .chain_update(DOMAIN)
        .finalize();
    let n = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]) % 10_000;
    format!("{n:04}")
}
