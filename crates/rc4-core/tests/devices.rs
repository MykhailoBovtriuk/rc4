#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use rc4_core::devices::{DeviceRecord, DeviceStore, FileDeviceStore};
use rc4_core::keystore::{FileKeyStore, KeyStore};

fn record(byte: u8, name: &str) -> DeviceRecord {
    DeviceRecord {
        public_key: [byte; 32],
        name: name.into(),
        added_at: 1_000,
        last_seen: 1_000,
    }
}

#[test]
fn add_list_remove_survive_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("devices.json");
    {
        let store = FileDeviceStore::open(&path).unwrap();
        assert_eq!(store.list(), [] as [rc4_core::devices::DeviceRecord; 0]);
        store.add(record(1, "iPhone")).unwrap();
        store.add(record(2, "Android")).unwrap();
        store.touch(&[1; 32], 5_000).unwrap();
    }
    let store = FileDeviceStore::open(&path).unwrap();
    assert_eq!(store.list().len(), 2);
    assert_eq!(store.get(&[1; 32]).unwrap().last_seen, 5_000);
    assert!(store.remove(&[2; 32]).unwrap());
    assert!(!store.remove(&[2; 32]).unwrap());

    let store = FileDeviceStore::open(&path).unwrap();
    assert_eq!(
        store.list(),
        vec![DeviceRecord {
            last_seen: 5_000,
            ..record(1, "iPhone")
        }]
    );
}

#[test]
fn adding_a_known_key_replaces_the_record() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileDeviceStore::open(dir.path().join("devices.json")).unwrap();
    store.add(record(1, "old")).unwrap();
    store.add(record(1, "new")).unwrap();
    assert_eq!(store.list(), vec![record(1, "new")]);
}

#[test]
fn keys_are_stored_as_base64url() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("devices.json");
    FileDeviceStore::open(&path)
        .unwrap()
        .add(record(0xff, "x"))
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("\"__________________________________________8\""),
        "{text}"
    );
}

#[test]
fn corrupted_file_is_an_error_not_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("devices.json");
    std::fs::write(&path, "{ not json").unwrap();
    assert!(FileDeviceStore::open(&path).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ not json");
}

#[test]
fn concurrent_adds_keep_both() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("devices.json");
    let store = Arc::new(FileDeviceStore::open(&path).unwrap());
    let threads: Vec<_> = (0..8u8)
        .map(|i| {
            let store = store.clone();
            std::thread::spawn(move || store.add(record(i, "p")).unwrap())
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(FileDeviceStore::open(&path).unwrap().list().len(), 8);
}

#[cfg(unix)]
#[test]
fn files_are_private_to_the_user() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let devices = dir.path().join("devices.json");
    FileDeviceStore::open(&devices)
        .unwrap()
        .add(record(1, "p"))
        .unwrap();
    let key = dir.path().join("agent.key");
    FileKeyStore::new(&key).load_or_create().unwrap();
    for p in [devices, key] {
        assert_eq!(
            std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

#[test]
fn key_store_creates_once_then_loads_the_same_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("agent.key");
    let first = FileKeyStore::new(&path).load_or_create().unwrap();
    let second = FileKeyStore::new(&path).load_or_create().unwrap();
    assert_eq!(first.public, second.public);
}

#[test]
fn key_store_refuses_a_damaged_key_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("agent.key");
    std::fs::write(&path, b"short").unwrap();
    assert!(FileKeyStore::new(&path).load_or_create().is_err());
}
