#![allow(clippy::unwrap_used)]
use rc4_crypto::{CryptoError, Handshake, Pattern, StaticKeypair, Transport};

fn xx_pair() -> (Transport, Transport, [u8; 32], [u8; 32]) {
    let phone = StaticKeypair::generate();
    let agent = StaticKeypair::generate();
    let mut i = Handshake::initiator(Pattern::Xx, &phone, None).unwrap();
    let mut r = Handshake::responder(Pattern::Xx, &agent).unwrap();

    let m1 = i.write(b"").unwrap();
    assert_eq!(r.read(&m1).unwrap(), b"");
    let m2 = r.write(b"{\"agentName\":\"desk\"}").unwrap();
    assert_eq!(i.read(&m2).unwrap(), b"{\"agentName\":\"desk\"}");
    assert_eq!(i.remote_static(), Some(agent.public));
    let m3 = i.write(b"{\"token\":\"t\"}").unwrap();
    assert_eq!(r.read(&m3).unwrap(), b"{\"token\":\"t\"}");
    assert_eq!(r.remote_static(), Some(phone.public));

    assert!(i.is_finished() && r.is_finished());
    let (it, ih) = i.into_transport().unwrap();
    let (rt, rh) = r.into_transport().unwrap();
    (it, rt, ih, rh)
}

#[test]
fn xx_completes_and_transport_round_trips() {
    let (mut phone, mut agent, ih, rh) = xx_pair();
    assert_eq!(ih, rh);
    let ct = phone.encrypt(b"ping").unwrap();
    assert_eq!(agent.decrypt(&ct).unwrap(), b"ping");
    let ct = agent.encrypt(b"pong").unwrap();
    assert_eq!(phone.decrypt(&ct).unwrap(), b"pong");
}

#[test]
fn ik_with_the_right_agent_key_succeeds() {
    let phone = StaticKeypair::generate();
    let agent = StaticKeypair::generate();
    let mut i = Handshake::initiator(Pattern::Ik, &phone, Some(agent.public)).unwrap();
    let mut r = Handshake::responder(Pattern::Ik, &agent).unwrap();
    let m1 = i.write(b"").unwrap();
    r.read(&m1).unwrap();
    assert_eq!(r.remote_static(), Some(phone.public));
    let m2 = r.write(b"").unwrap();
    i.read(&m2).unwrap();
    let (mut it, _) = i.into_transport().unwrap();
    let (mut rt, _) = r.into_transport().unwrap();
    assert_eq!(rt.decrypt(&it.encrypt(b"x").unwrap()).unwrap(), b"x");
}

#[test]
fn ik_with_a_wrong_agent_key_fails_on_the_responder() {
    let phone = StaticKeypair::generate();
    let agent = StaticKeypair::generate();
    let other = StaticKeypair::generate();
    let mut i = Handshake::initiator(Pattern::Ik, &phone, Some(other.public)).unwrap();
    let mut r = Handshake::responder(Pattern::Ik, &agent).unwrap();
    let m1 = i.write(b"").unwrap();
    assert!(r.read(&m1).is_err());
}

#[test]
fn ik_initiator_needs_the_agent_key() {
    let phone = StaticKeypair::generate();
    assert!(Handshake::initiator(Pattern::Ik, &phone, None).is_err());
}

#[test]
fn unfinished_handshake_cannot_become_transport() {
    let phone = StaticKeypair::generate();
    let i = Handshake::initiator(Pattern::Xx, &phone, None).unwrap();
    assert!(matches!(i.into_transport(), Err(CryptoError::NotFinished)));
}

#[test]
fn tampered_message_fails_to_decrypt() {
    let (mut phone, mut agent, _, _) = xx_pair();
    let mut ct = phone.encrypt(b"volume.step").unwrap();
    ct[0] ^= 1;
    assert!(matches!(agent.decrypt(&ct), Err(CryptoError::Decrypt)));
}

#[test]
fn replayed_message_fails_to_decrypt() {
    let (mut phone, mut agent, _, _) = xx_pair();
    let ct = phone.encrypt(b"volume.step").unwrap();
    agent.decrypt(&ct).unwrap();
    assert!(matches!(agent.decrypt(&ct), Err(CryptoError::Decrypt)));
}

#[test]
fn oversized_plaintext_is_refused() {
    let (mut phone, _, _, _) = xx_pair();
    let big = vec![0u8; rc4_proto::MAX_MESSAGE_BYTES + 1];
    assert!(matches!(phone.encrypt(&big), Err(CryptoError::TooLarge)));
    assert!(phone.encrypt(&big[..rc4_proto::MAX_MESSAGE_BYTES]).is_ok());
}
