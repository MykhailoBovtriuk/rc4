#![allow(clippy::unwrap_used)]
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rc4_proto::{ALL_ACTIONS, Outgoing, decode_incoming};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Invalid {
    code: String,
    message: Value,
}

fn load<T: for<'de> Deserialize<'de>>(name: &str) -> BTreeMap<String, T> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../proto/fixtures")
        .join(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn is_incoming(msg: &Value) -> bool {
    matches!(msg["type"].as_str(), Some("cmd" | "ping"))
}

#[test]
fn valid_incoming_fixtures_decode() {
    for (name, msg) in load::<Value>("valid.json") {
        if is_incoming(&msg)
            && let Err(err) = decode_incoming(msg.to_string().as_bytes())
        {
            panic!("{name}: {err}");
        }
    }
}

#[test]
fn valid_outgoing_fixtures_round_trip() {
    for (name, msg) in load::<Value>("valid.json") {
        if is_incoming(&msg) {
            continue;
        }
        let parsed: Outgoing =
            serde_json::from_value(msg.clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let back: Value = serde_json::from_str(&parsed.to_json()).unwrap();
        assert_eq!(back, msg, "{name}");
    }
}

#[test]
fn every_action_has_a_cmd_fixture() {
    let valid = load::<Value>("valid.json");
    for action in ALL_ACTIONS {
        let key = format!("cmd-{action}");
        assert!(valid.contains_key(&key), "missing {key}");
    }
}

#[test]
fn invalid_fixtures_fail_with_their_code() {
    for (name, case) in load::<Invalid>("invalid.json") {
        let err = decode_incoming(case.message.to_string().as_bytes()).expect_err(&name);
        assert_eq!(err.code.as_str(), case.code, "{name}: {err}");
    }
}
