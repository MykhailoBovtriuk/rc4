#![allow(clippy::unwrap_used)]
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use rc4_core::clock::SystemClock;
use rc4_core::devices::FileDeviceStore;
use rc4_core::pairing::PairingManager;
use rc4_core::session::{Approver, SessionDeps};
use rc4_crypto::StaticKeypair;
use rc4_platform::fake::FakePlatform;
use rc4_proto::{Language, Os, Theme};
use rc4_server::{AssetSource, RunningServer, ServerConfig, serve};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

struct Yes;

impl Approver for Yes {
    fn show_code(&self, _: &str, _: &str) -> bool {
        false
    }
}

async fn start(dir: &tempfile::TempDir, ports: std::ops::RangeInclusive<u16>) -> RunningServer {
    start_with(dir, ports, Arc::new(FakePlatform::new(vec!["volume.step"]))).await
}

async fn start_with(
    dir: &tempfile::TempDir,
    ports: std::ops::RangeInclusive<u16>,
    platform: Arc<FakePlatform>,
) -> RunningServer {
    let remote = dir.path().join("remote");
    std::fs::create_dir_all(remote.join("assets")).unwrap();
    std::fs::write(
        remote.join("index.html"),
        "<!doctype html><title>rc4</title>",
    )
    .unwrap();
    std::fs::write(remote.join("assets/app.js"), "console.log(1)").unwrap();

    let keypair = Arc::new(StaticKeypair::generate());
    let devices = Arc::new(FileDeviceStore::open(dir.path().join("devices.json")).unwrap());
    let pairing = Arc::new(PairingManager::new(Arc::new(SystemClock)));
    serve(ServerConfig {
        bind_ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port_range: ports,
        deps_factory: Arc::new(move || SessionDeps {
            keypair: keypair.clone(),
            devices: devices.clone(),
            pairing: pairing.clone(),
            platform: platform.clone(),
            approver: Arc::new(Yes),
            clock: Arc::new(SystemClock),
            agent_name: "desk".into(),
            os: Os::Macos,
            language: tokio::sync::watch::Sender::new(Language::En).subscribe(),
            theme: tokio::sync::watch::Sender::new(Theme::Dark).subscribe(),
        }),
        assets: AssetSource::Dir(remote),
        extra_routes: None,
    })
    .await
    .unwrap()
}

fn header<'a>(r: &'a reqwest::Response, name: &str) -> &'a str {
    r.headers().get(name).map_or("", |v| v.to_str().unwrap())
}

#[tokio::test]
async fn health_answers_with_security_headers() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir, 47910..=47919).await;
    let r = reqwest::get(format!("http://{}/health", server.local_addr))
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(
        header(&r, "content-security-policy"),
        "default-src 'self'; connect-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'"
    );
    assert_eq!(header(&r, "x-content-type-options"), "nosniff");
    assert_eq!(header(&r, "referrer-policy"), "no-referrer");
    let body: serde_json::Value = serde_json::from_str(&r.text().await.unwrap()).unwrap();
    assert_eq!(body["ok"], true);
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn index_is_never_cached_and_assets_are_served() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir, 47920..=47929).await;
    let r = reqwest::get(format!("http://{}/", server.local_addr))
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(header(&r, "cache-control"), "no-store");
    assert!(header(&r, "content-type").starts_with("text/html"));

    let r = reqwest::get(format!("http://{}/assets/app.js", server.local_addr))
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert!(header(&r, "content-type").starts_with("text/javascript"));
    assert_eq!(header(&r, "x-content-type-options"), "nosniff");

    let r = reqwest::get(format!(
        "http://{}/assets/../../devices.json",
        server.local_addr
    ))
    .await
    .unwrap();
    assert_eq!(r.status(), 404);
    let r = reqwest::get(format!("http://{}/assets/missing.js", server.local_addr))
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
}

#[tokio::test]
async fn ws_from_a_foreign_origin_is_forbidden() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir, 47930..=47939).await;
    let mut req = format!("ws://{}/ws", server.local_addr)
        .into_client_request()
        .unwrap();
    req.headers_mut()
        .insert("origin", "http://evil.example".parse().unwrap());
    let err = tokio_tungstenite::connect_async(req).await.unwrap_err();
    let tokio_tungstenite::tungstenite::Error::Http(resp) = err else {
        panic!("expected an HTTP error, got {err:?}")
    };
    assert_eq!(resp.status(), 403);
}

#[tokio::test]
async fn ws_from_its_own_origin_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir, 47940..=47949).await;
    let mut req = format!("ws://{}/ws", server.local_addr)
        .into_client_request()
        .unwrap();
    let origin = format!("http://{}", server.local_addr);
    req.headers_mut().insert("origin", origin.parse().unwrap());
    assert!(tokio_tungstenite::connect_async(req).await.is_ok());
}

#[tokio::test]
async fn second_server_takes_the_next_port() {
    let dir = tempfile::tempdir().unwrap();
    let first = start(&dir, 47950..=47959).await;
    let dir2 = tempfile::tempdir().unwrap();
    let second = start(&dir2, 47950..=47959).await;
    assert_eq!(first.local_addr.port(), 47950);
    assert_eq!(second.local_addr.port(), 47951);
}

#[tokio::test]
async fn all_ports_busy_is_an_error_naming_them() {
    let dir = tempfile::tempdir().unwrap();
    let _held = start(&dir, 47960..=47960).await;
    let cfg_err = rc4_server::bind_first(IpAddr::V4(Ipv4Addr::LOCALHOST), 47960..=47960)
        .await
        .unwrap_err();
    assert!(cfg_err.to_string().contains("47960"), "{cfg_err}");
}

#[tokio::test]
async fn text_frame_closes_4400() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir, 47970..=47979).await;
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws", server.local_addr))
        .await
        .unwrap();
    ws.send(Message::text("{\"v\":1}")).await.unwrap();
    let msg = ws.next().await.unwrap().unwrap();
    let Message::Close(Some(frame)) = msg else {
        panic!("expected close, got {msg:?}")
    };
    assert_eq!(frame.code, CloseCode::from(4400));
}

#[tokio::test]
async fn binary_garbage_closes_4400() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir, 47980..=47989).await;
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws", server.local_addr))
        .await
        .unwrap();
    ws.send(Message::binary(vec![0x09, 1, 2])).await.unwrap();
    let Message::Close(Some(frame)) = ws.next().await.unwrap().unwrap() else {
        panic!("expected close")
    };
    assert_eq!(frame.code, CloseCode::from(4400));
}

#[tokio::test]
async fn icons_are_served_from_the_platform() {
    let dir = tempfile::tempdir().unwrap();
    let platform = Arc::new(FakePlatform::new(vec![]));
    platform.set_icon("com.x", vec![0x89, b'P', b'N', b'G']);
    let server = start_with(&dir, 47990..=47999, platform).await;
    let base = format!("http://{}", server.local_addr);
    let r = reqwest::get(format!("{base}/icons/com.x.png"))
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(header(&r, "content-type"), "image/png");
    assert_eq!(r.bytes().await.unwrap().as_ref(), &[0x89, b'P', b'N', b'G']);
    let missing = reqwest::get(format!("{base}/icons/com.y.png"))
        .await
        .unwrap();
    assert_eq!(missing.status(), 404);
    let not_png = reqwest::get(format!("{base}/icons/com.x")).await.unwrap();
    assert_eq!(not_png.status(), 404);
}
