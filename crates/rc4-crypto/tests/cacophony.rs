#![allow(clippy::unwrap_used)]
use rc4_crypto::testing::{Role, handshake_with_fixed_keys};
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    vectors: Vec<Vector>,
}

#[derive(Deserialize)]
struct Vector {
    protocol_name: String,
    init_prologue: String,
    init_static: String,
    init_ephemeral: String,
    init_remote_static: Option<String>,
    resp_prologue: String,
    resp_static: String,
    resp_ephemeral: String,
    handshake_hash: String,
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct Message {
    payload: String,
    ciphertext: String,
}

fn key(hex_str: &str) -> [u8; 32] {
    hex::decode(hex_str).unwrap().try_into().unwrap()
}

fn load() -> File {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../proto/vectors/noise/cacophony-subset.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn both_rc4_patterns_are_covered() {
    let names: Vec<_> = load()
        .vectors
        .into_iter()
        .map(|v| v.protocol_name)
        .collect();
    assert!(names.contains(&rc4_crypto::XX_PARAMS.to_string()));
    assert!(names.contains(&rc4_crypto::IK_PARAMS.to_string()));
}

#[test]
fn snow_matches_cacophony_vectors() {
    for v in load().vectors {
        let mut init = handshake_with_fixed_keys(
            &v.protocol_name,
            Role::Initiator,
            &hex::decode(&v.init_prologue).unwrap(),
            key(&v.init_static),
            key(&v.init_ephemeral),
            v.init_remote_static.as_deref().map(key),
        )
        .unwrap();
        let mut resp = handshake_with_fixed_keys(
            &v.protocol_name,
            Role::Responder,
            &hex::decode(&v.resp_prologue).unwrap(),
            key(&v.resp_static),
            key(&v.resp_ephemeral),
            None,
        )
        .unwrap();

        let mut messages = v.messages.iter().enumerate();
        while !(init.is_finished() && resp.is_finished()) {
            let (i, m) = messages.next().expect("vector has all handshake messages");
            let (writer, reader) = if i % 2 == 0 {
                (&mut init, &mut resp)
            } else {
                (&mut resp, &mut init)
            };
            let payload = hex::decode(&m.payload).unwrap();
            let ct = writer.write(&payload).unwrap();
            assert_eq!(
                hex::encode(&ct),
                m.ciphertext,
                "{} message {i}",
                v.protocol_name
            );
            assert_eq!(reader.read(&ct).unwrap(), payload);
        }

        let (mut init_t, init_h) = init.into_transport().unwrap();
        let (mut resp_t, resp_h) = resp.into_transport().unwrap();
        assert_eq!(hex::encode(init_h), v.handshake_hash, "{}", v.protocol_name);
        assert_eq!(init_h, resp_h);

        for (i, m) in messages {
            let (writer, reader) = if i % 2 == 0 {
                (&mut init_t, &mut resp_t)
            } else {
                (&mut resp_t, &mut init_t)
            };
            let payload = hex::decode(&m.payload).unwrap();
            let ct = writer.encrypt(&payload).unwrap();
            assert_eq!(
                hex::encode(&ct),
                m.ciphertext,
                "{} message {i}",
                v.protocol_name
            );
            assert_eq!(reader.decrypt(&ct).unwrap(), payload);
        }
    }
}
