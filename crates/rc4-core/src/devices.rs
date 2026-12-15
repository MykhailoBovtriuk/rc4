use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::b64;
use crate::fsutil::write_private_atomic;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceRecord {
    #[serde(with = "b64::key")]
    pub public_key: [u8; 32],
    pub name: String,
    pub added_at: u64,
    pub last_seen: u64,
}

pub trait DeviceStore: Send + Sync {
    fn list(&self) -> Vec<DeviceRecord>;
    fn get(&self, pk: &[u8; 32]) -> Option<DeviceRecord>;
    /// Replaces the record if the key is already known.
    fn add(&self, r: DeviceRecord) -> io::Result<()>;
    fn remove(&self, pk: &[u8; 32]) -> io::Result<bool>;
    fn touch(&self, pk: &[u8; 32], now: u64) -> io::Result<()>;
}

#[derive(Serialize, Deserialize)]
struct FileFormat {
    version: u32,
    devices: Vec<DeviceRecord>,
}

pub struct FileDeviceStore {
    path: PathBuf,
    devices: Mutex<Vec<DeviceRecord>>,
}

impl FileDeviceStore {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let devices = match std::fs::read(&path) {
            Ok(bytes) => {
                let file: FileFormat = serde_json::from_slice(&bytes).map_err(|e| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{} is damaged: {e}", path.display()),
                    )
                })?;
                file.devices
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e),
        };
        Ok(Self {
            path,
            devices: Mutex::new(devices),
        })
    }

    fn update<T>(&self, f: impl FnOnce(&mut Vec<DeviceRecord>) -> T) -> io::Result<T> {
        let mut devices = self
            .devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut next = devices.clone();
        let out = f(&mut next);
        let json = serde_json::to_vec_pretty(&FileFormat {
            version: 1,
            devices: next.clone(),
        })?;
        write_private_atomic(&self.path, &json)?;
        *devices = next;
        Ok(out)
    }

    fn read(&self) -> std::sync::MutexGuard<'_, Vec<DeviceRecord>> {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl DeviceStore for FileDeviceStore {
    fn list(&self) -> Vec<DeviceRecord> {
        self.read().clone()
    }

    fn get(&self, pk: &[u8; 32]) -> Option<DeviceRecord> {
        self.read().iter().find(|d| &d.public_key == pk).cloned()
    }

    fn add(&self, r: DeviceRecord) -> io::Result<()> {
        self.update(|devices| {
            devices.retain(|d| d.public_key != r.public_key);
            devices.push(r);
        })
    }

    fn remove(&self, pk: &[u8; 32]) -> io::Result<bool> {
        if self.get(pk).is_none() {
            return Ok(false);
        }
        self.update(|devices| {
            let before = devices.len();
            devices.retain(|d| &d.public_key != pk);
            devices.len() != before
        })
    }

    fn touch(&self, pk: &[u8; 32], now: u64) -> io::Result<()> {
        self.update(|devices| {
            if let Some(d) = devices.iter_mut().find(|d| &d.public_key == pk) {
                d.last_seen = now;
            }
        })
    }
}
