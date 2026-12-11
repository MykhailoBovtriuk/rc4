use std::net::{IpAddr, Ipv4Addr};
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::Arc;

use rc4_core::keystore::{FileKeyStore, KeyStore};
use rc4_core::session::Approver;
use rc4_platform::Platform;
use rc4_server::{AssetSource, DEFAULT_PORTS};

use crate::AgentError;

pub struct AgentConfig {
    pub data_dir: PathBuf,
    pub ports: RangeInclusive<u16>,
    pub bind: IpAddr,
    pub assets: AssetSource,
    pub platform: Arc<dyn Platform>,
    pub extra_routes: Option<axum::Router>,
    pub approver: Arc<dyn Approver>,
    pub keys: Arc<dyn KeyStore>,
    pub agent_name: String,
}

impl AgentConfig {
    /// The settings the CLI and the desktop app share; each overrides what it needs.
    pub fn new(
        data_dir: PathBuf,
        platform: Arc<dyn Platform>,
        approver: Arc<dyn Approver>,
    ) -> Self {
        Self {
            keys: Arc::new(FileKeyStore::new(data_dir.join("agent.key"))),
            data_dir,
            ports: DEFAULT_PORTS,
            bind: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            assets: AssetSource::Embedded,
            platform,
            extra_routes: None,
            approver,
            agent_name: host_name(),
        }
    }
}

pub fn default_data_dir() -> Result<PathBuf, AgentError> {
    Ok(dirs::config_dir()
        .ok_or(AgentError::NoConfigDir)?
        .join("rc4"))
}

pub fn host_name() -> String {
    gethostname::gethostname().to_string_lossy().into_owned()
}
