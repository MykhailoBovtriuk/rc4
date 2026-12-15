#![allow(clippy::unwrap_used)]
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

use rc4_agent::{Agent, AgentConfig, AgentError};
use rc4_core::devices::DeviceRecord;
use rc4_core::keystore::FileKeyStore;
use rc4_core::session::Approver;
use rc4_platform::fake::FakePlatform;
use rc4_server::AssetSource;

struct NoApprover;
impl Approver for NoApprover {
    fn show_code(&self, _: &str, _: &str) -> bool {
        true
    }
}

async fn agent(dir: &tempfile::TempDir) -> (Agent, Arc<FakePlatform>) {
    let fake = Arc::new(FakePlatform::new(vec!["volume.step"]));
    let agent = Agent::start(AgentConfig {
        data_dir: dir.path().to_path_buf(),
        ports: 0..=0,
        bind: IpAddr::V4(Ipv4Addr::LOCALHOST),
        assets: AssetSource::Embedded,
        platform: fake.clone(),
        extra_routes: None,
        approver: Arc::new(NoApprover),
        keys: Arc::new(FileKeyStore::new(dir.path().join("agent.key"))),
        agent_name: "desk".into(),
    })
    .await
    .unwrap();
    (agent, fake)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap()
}

#[tokio::test]
async fn pair_link_has_token_and_fingerprint() {
    let dir = tempfile::tempdir().unwrap();
    let (agent, _) = agent(&dir).await;
    let link = agent.pair_link();
    let port = agent.port();
    assert!(
        link.url
            .starts_with(&format!("http://127.0.0.1:{port}/#pair=")),
        "{}",
        link.url
    );
    assert!(link.url.contains("&k="), "{}", link.url);
    assert_eq!(agent.lan_ips(), vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]);
    let left = link.expires_at_ms.saturating_sub(now_ms());
    assert!((110_000..=120_000).contains(&left), "{left}");
    agent.stop().await;
}

#[tokio::test]
async fn pair_link_reuses_live_offer_and_new_pair_link_replaces_it() {
    let dir = tempfile::tempdir().unwrap();
    let (agent, _) = agent(&dir).await;
    let first = agent.pair_link();
    assert_eq!(agent.pair_link(), first);
    let fresh = agent.new_pair_link();
    assert_ne!(fresh.url, first.url);
    assert_eq!(agent.pair_link(), fresh);
    agent.stop().await;
}

#[tokio::test]
async fn revoke_removes_device() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("devices.json"),
        serde_json_device(&DeviceRecord {
            public_key: [7; 32],
            name: "iPhone".into(),
            added_at: 1,
            last_seen: now_ms(),
        }),
    )
    .unwrap();
    let (agent, _) = agent(&dir).await;
    assert_eq!(agent.devices().len(), 1);
    assert!(agent.revoke(&[7; 32]).unwrap());
    assert_eq!(agent.devices(), [] as [rc4_core::devices::DeviceRecord; 0]);
    assert!(!agent.revoke(&[7; 32]).unwrap());
    agent.stop().await;
}

#[tokio::test]
async fn paused_agent_refuses_actions() {
    use rc4_platform::{Platform, PlatformError};
    let dir = tempfile::tempdir().unwrap();
    let (agent, fake) = agent(&dir).await;
    agent.set_paused(true);
    assert!(agent.paused());
    let err = agent
        .platform()
        .execute(&rc4_proto::Action::VolumeStep { delta: 0.1 })
        .unwrap_err();
    assert_eq!(err, PlatformError::Permission("paused".into()));
    assert_eq!(fake.executed(), [] as [rc4_proto::Action; 0]);
    agent.stop().await;
}

fn serde_json_device(d: &DeviceRecord) -> String {
    format!(
        r#"{{"version":1,"devices":[{}]}}"#,
        serde_json::to_string(d).unwrap()
    )
}

#[tokio::test]
async fn phones_idle_for_8_hours_drop_out_of_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let old = now_ms() - rc4_core::session::SESSION_TTL_MS - 1;
    std::fs::write(
        dir.path().join("devices.json"),
        format!(
            r#"{{"version":1,"devices":[{},{}]}}"#,
            serde_json::to_string(&DeviceRecord {
                public_key: [1; 32],
                name: "old".into(),
                added_at: old,
                last_seen: old
            })
            .unwrap(),
            serde_json::to_string(&DeviceRecord {
                public_key: [2; 32],
                name: "fresh".into(),
                added_at: old,
                last_seen: now_ms()
            })
            .unwrap(),
        ),
    )
    .unwrap();
    let (agent, _) = agent(&dir).await;
    let names: Vec<String> = agent.devices().into_iter().map(|d| d.name).collect();
    assert_eq!(names, vec!["fresh"]);
    agent.stop().await;
}

#[test]
fn config_new_fills_the_shared_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AgentConfig::new(
        dir.path().to_path_buf(),
        Arc::new(FakePlatform::new(vec![])),
        Arc::new(NoApprover),
    );
    assert_eq!(cfg.data_dir, dir.path());
    assert_eq!(cfg.ports, rc4_server::DEFAULT_PORTS);
    assert_eq!(cfg.bind, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    assert!(matches!(cfg.assets, AssetSource::Embedded));
    assert!(cfg.extra_routes.is_none());
    assert_eq!(cfg.agent_name, rc4_agent::host_name());
}

#[tokio::test]
async fn start_reports_an_unusable_data_dir_as_a_typed_error() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("not-a-dir");
    std::fs::write(&file, b"").unwrap();
    let mut cfg = AgentConfig::new(
        file.clone(),
        Arc::new(FakePlatform::new(vec![])),
        Arc::new(NoApprover),
    );
    cfg.ports = 0..=0;
    let err = Agent::start(cfg).await.err().unwrap();
    assert!(matches!(err, AgentError::DataDir { ref path, .. } if *path == file));
}
