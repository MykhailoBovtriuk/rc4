#![allow(clippy::unwrap_used)]
#[test]
fn protocol_version_is_one() {
    assert_eq!(rc4_proto::PROTOCOL_VERSION, 1);
}
