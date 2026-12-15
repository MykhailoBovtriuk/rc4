#![allow(clippy::unwrap_used)]
use rc4_crypto::{StaticKeypair, fingerprint, pairing_code};

const BASE64URL: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

#[test]
fn fingerprint_of_zero_key_is_pinned() {
    let fp = fingerprint(&[0u8; 32]);
    assert_eq!(fp.len(), 14);
    assert!(fp.chars().all(|c| BASE64URL.contains(c)));
    assert_eq!(fp, fingerprint(&[0u8; 32]));
    assert_eq!(fp, "MgteqZ5lO8K1kw");
}

#[test]
fn pairing_code_of_zero_hash_is_pinned() {
    let code = pairing_code(&[0u8; 32]);
    assert_eq!(code.len(), 4);
    assert!(code.bytes().all(|b| b.is_ascii_digit()));
    assert_eq!(code, "1626");
}

#[test]
fn private_key_reproduces_public_key() {
    let original = StaticKeypair::generate();
    let restored = StaticKeypair::from_private(*original.private_bytes());
    assert_eq!(restored.public, original.public);
    assert_ne!(original.public, [0u8; 32]);
}

#[test]
fn generated_keys_differ() {
    assert_ne!(
        StaticKeypair::generate().public,
        StaticKeypair::generate().public
    );
}
