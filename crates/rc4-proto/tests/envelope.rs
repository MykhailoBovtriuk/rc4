#![allow(clippy::unwrap_used)]
use rc4_proto::{Action, ErrorCode, Incoming, MAX_MESSAGE_BYTES, Outgoing, decode_incoming};

#[test]
fn decode_ping() {
    let got = decode_incoming(br#"{"v":1,"type":"ping","t":5}"#).unwrap();
    assert_eq!(got, Incoming::Ping { t: 5 });
}

#[test]
fn decode_cmd_ignores_unknown_fields() {
    let got = decode_incoming(
        br#"{"v":1,"type":"cmd","id":7,"action":"volume.step","args":{"delta":0.05,"extra":true},"future":1}"#,
    )
    .unwrap();
    assert_eq!(
        got,
        Incoming::Cmd {
            id: Some(7),
            action: Action::VolumeStep { delta: 0.05 }
        }
    );
}

#[test]
fn decode_unit_action_ignores_args() {
    let got = decode_incoming(
        br#"{"v":1,"type":"cmd","id":1,"action":"media.playPause","args":{"x":1}}"#,
    )
    .unwrap();
    assert_eq!(
        got,
        Incoming::Cmd {
            id: Some(1),
            action: Action::MediaPlayPause
        }
    );
}

#[test]
fn newer_remote_extra_arg_still_executes() {
    let got = decode_incoming(
        br#"{"v":1,"type":"cmd","id":2,"action":"volume.set","args":{"level":0.5,"curve":"log"}}"#,
    )
    .unwrap();
    assert_eq!(
        got,
        Incoming::Cmd {
            id: Some(2),
            action: Action::VolumeSet { level: 0.5 }
        }
    );
}

#[test]
fn unknown_action_is_unsupported() {
    let err =
        decode_incoming(br#"{"v":1,"type":"cmd","id":7,"action":"teleport.now"}"#).unwrap_err();
    assert_eq!(err.code, ErrorCode::Unsupported);
    assert_eq!(err.id, Some(7));
}

#[test]
fn wrong_major_version() {
    let err = decode_incoming(br#"{"v":2,"type":"ping","t":1}"#).unwrap_err();
    assert_eq!(err.code, ErrorCode::Unsupported);
    assert!(err.message.contains("version"), "{}", err.message);
}

#[test]
fn oversized_message() {
    let padding = "x".repeat(MAX_MESSAGE_BYTES + 1 - r#"{"v":1,"type":"ping","t":1,"p":""}"#.len());
    let msg = format!(r#"{{"v":1,"type":"ping","t":1,"p":"{padding}"}}"#);
    assert_eq!(msg.len(), 60_001);
    let err = decode_incoming(msg.as_bytes()).unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidArgs);
}

#[test]
fn not_json() {
    let err = decode_incoming(b"hello").unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidArgs);
    assert_eq!(err.id, None);
}

#[test]
fn cmd_without_id_is_invalid() {
    let err = decode_incoming(br#"{"v":1,"type":"cmd","action":"media.next"}"#).unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidArgs);
    assert_eq!(err.id, None);
    let json: serde_json::Value = serde_json::from_str(&Outgoing::Err(err).to_json()).unwrap();
    assert_eq!(json["id"], serde_json::Value::Null);
}

#[test]
fn pointer_cmd_needs_no_id() {
    let got =
        decode_incoming(br#"{"v":1,"type":"cmd","action":"pointer.move","args":{"dx":3,"dy":-4}}"#)
            .unwrap();
    assert_eq!(
        got,
        Incoming::Cmd {
            id: None,
            action: Action::PointerMove { dx: 3.0, dy: -4.0 }
        }
    );
}

#[test]
fn ack_serialises() {
    assert_eq!(
        Outgoing::Ack { id: 3 }.to_json(),
        r#"{"v":1,"type":"ack","id":3}"#
    );
}
