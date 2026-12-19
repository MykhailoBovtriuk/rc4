use std::io;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use rc4_core::clock::{Clock, SystemClock};
use rc4_core::devices::{DeviceRecord, DeviceStore, FileDeviceStore};
use rc4_core::pairing::{Offer, PairingManager};
use rc4_core::pause::PausablePlatform;
use rc4_core::session::{SESSION_TTL_MS, SessionDeps};
use rc4_proto::{Language, Os, Theme};
use rc4_server::{RunningServer, ServerConfig};
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

use crate::{AgentConfig, AgentError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairLink {
    pub url: String,
    pub expires_at_ms: u64,
}

type Running = (oneshot::Sender<()>, JoinHandle<io::Result<()>>);

pub struct Agent {
    devices: Arc<FileDeviceStore>,
    pairing: Arc<PairingManager>,
    platform: Arc<PausablePlatform>,
    language: watch::Sender<Language>,
    theme: watch::Sender<Theme>,
    fingerprint: String,
    bind: IpAddr,
    port: u16,
    running: Mutex<Option<Running>>,
}

pub fn current_os() -> Os {
    if cfg!(target_os = "macos") {
        Os::Macos
    } else if cfg!(target_os = "windows") {
        Os::Windows
    } else {
        Os::Linux
    }
}

/// Wakes the phones only when the value is really new.
fn replace<T: PartialEq>(sender: &watch::Sender<T>, value: T) {
    sender.send_if_modified(|current| {
        let changed = *current != value;
        *current = value;
        changed
    });
}

impl Agent {
    pub async fn start(cfg: AgentConfig) -> Result<Self, AgentError> {
        let dir = &cfg.data_dir;
        std::fs::create_dir_all(dir).map_err(|source| AgentError::DataDir {
            path: dir.clone(),
            source,
        })?;
        let keypair = Arc::new(cfg.keys.load_or_create().map_err(AgentError::Keys)?);
        let devices =
            Arc::new(FileDeviceStore::open(dir.join("devices.json")).map_err(AgentError::Devices)?);
        let pairing = Arc::new(PairingManager::new(Arc::new(SystemClock)));
        let platform = Arc::new(PausablePlatform::new(cfg.platform));
        let (language, theme) = (watch::Sender::default(), watch::Sender::default());
        let factory = {
            let (language, theme) = (language.subscribe(), theme.subscribe());
            let (keypair, devices, pairing, platform) = (
                keypair.clone(),
                devices.clone(),
                pairing.clone(),
                platform.clone(),
            );
            let (approver, agent_name) = (cfg.approver, cfg.agent_name);
            move || SessionDeps {
                keypair: keypair.clone(),
                devices: devices.clone(),
                pairing: pairing.clone(),
                platform: platform.clone(),
                approver: approver.clone(),
                clock: Arc::new(SystemClock),
                agent_name: agent_name.clone(),
                os: current_os(),
                language: language.clone(),
                theme: theme.clone(),
            }
        };
        let RunningServer {
            local_addr,
            shutdown,
            task,
            ..
        } = rc4_server::serve(ServerConfig {
            bind_ip: cfg.bind,
            port_range: cfg.ports,
            deps_factory: Arc::new(factory),
            assets: cfg.assets,
            extra_routes: cfg.extra_routes,
        })
        .await
        .map_err(AgentError::Server)?;
        Ok(Self {
            devices,
            pairing,
            platform,
            language,
            theme,
            fingerprint: rc4_crypto::fingerprint(&keypair.public),
            bind: cfg.bind,
            port: local_addr.port(),
            running: Mutex::new(Some((shutdown, task))),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Read again on every call so a switch between Wi-Fi and Ethernet shows up in the next QR.
    pub fn lan_urls(&self) -> Vec<String> {
        rc4_server::lan_urls(self.bind, self.port)
    }

    pub fn lan_ips(&self) -> Vec<IpAddr> {
        self.lan_urls()
            .iter()
            .filter_map(|u| {
                let host = u.trim_start_matches("http://").split(':').next()?;
                host.parse().ok()
            })
            .collect()
    }

    pub fn pair_links(&self, offer: &Offer) -> Vec<String> {
        self.lan_urls()
            .iter()
            .map(|u| format!("{u}#pair={}&k={}", offer.token_b64, self.fingerprint))
            .collect()
    }

    fn link(&self, offer: &Offer) -> PairLink {
        PairLink {
            url: self.pair_links(offer).swap_remove(0),
            expires_at_ms: offer.expires_at,
        }
    }

    pub fn pair_link(&self) -> PairLink {
        let offer = self
            .pairing
            .active_offer()
            .unwrap_or_else(|| self.pairing.create_offer());
        self.link(&offer)
    }

    pub fn new_pair_link(&self) -> PairLink {
        self.link(&self.pairing.create_offer())
    }

    pub fn active_offer(&self) -> Option<Offer> {
        self.pairing.active_offer()
    }

    pub fn create_offer(&self) -> Offer {
        self.pairing.create_offer()
    }

    /// Phones whose 8 hours ran out are removed here too, so lists never show them.
    pub fn devices(&self) -> Vec<DeviceRecord> {
        let now = SystemClock.now_ms();
        let (live, expired): (Vec<_>, Vec<_>) = self
            .devices
            .list()
            .into_iter()
            .partition(|d| now.saturating_sub(d.last_seen) <= SESSION_TTL_MS);
        for d in expired {
            let _ = self.devices.remove(&d.public_key);
        }
        live
    }

    /// A phone still connected is dropped on its next message (`4401`).
    pub fn revoke(&self, key: &[u8; 32]) -> io::Result<bool> {
        self.devices.remove(key)
    }

    pub fn platform(&self) -> Arc<PausablePlatform> {
        self.platform.clone()
    }

    pub fn set_paused(&self, on: bool) {
        self.platform.set_paused(on);
    }

    pub fn paused(&self) -> bool {
        self.platform.paused()
    }

    pub fn set_natural_scroll(&self, on: bool) {
        self.platform.set_natural_scroll(on);
    }

    /// Phones that are connected switch at once, the others when they open the page.
    pub fn set_language(&self, language: Language) {
        replace(&self.language, language);
    }

    /// Reaches the phones the same way as the language.
    pub fn set_theme(&self, theme: Theme) {
        replace(&self.theme, theme);
    }

    /// Serves until `stop` resolves or the server fails. Only the first call waits.
    pub async fn run_until(&self, stop: impl Future<Output = ()>) -> Result<(), AgentError> {
        let Some((shutdown, task)) = self
            .running
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        else {
            return Ok(());
        };
        tokio::select! {
            () = stop => {
                let _ = shutdown.send(());
                Ok(())
            }
            res = task => match res {
                Ok(Ok(())) => Ok(()),
                Ok(Err(e)) => Err(AgentError::Server(e)),
                Err(e) => Err(e.into()),
            },
        }
    }

    pub async fn stop(&self) {
        let _ = self.run_until(std::future::ready(())).await;
    }
}
