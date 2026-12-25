#![allow(clippy::unwrap_used)]
//! What a person reading the log learns about the phones that tried to open rc4.
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rc4_core::clock::SystemClock;
use rc4_core::devices::FileDeviceStore;
use rc4_core::pairing::PairingManager;
use rc4_core::session::{Approver, SessionDeps};
use rc4_crypto::StaticKeypair;
use rc4_platform::fake::FakePlatform;
use rc4_proto::{Language, Os, Theme};
use rc4_server::{AssetSource, RunningServer, ServerConfig, serve};

static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Capture;

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        if record.target().starts_with("rc4") {
            LINES.lock().unwrap().push(record.args().to_string());
        }
    }
    fn flush(&self) {}
}

struct No;

impl Approver for No {
    fn show_code(&self, _: &str, _: &str) -> bool {
        true
    }
}

async fn start(dir: &tempfile::TempDir) -> RunningServer {
    let _ = log::set_logger(&Capture);
    log::set_max_level(log::LevelFilter::Info);
    let remote = dir.path().join("remote");
    std::fs::create_dir_all(&remote).unwrap();
    std::fs::write(remote.join("index.html"), "<title>rc4</title>").unwrap();
    let keypair = Arc::new(StaticKeypair::generate());
    let devices = Arc::new(FileDeviceStore::open(dir.path().join("devices.json")).unwrap());
    let pairing = Arc::new(PairingManager::new(Arc::new(SystemClock)));
    serve(ServerConfig {
        bind_ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port_range: 47940..=47959,
        deps_factory: Arc::new(move || SessionDeps {
            keypair: keypair.clone(),
            devices: devices.clone(),
            pairing: pairing.clone(),
            platform: Arc::new(FakePlatform::new(vec!["volume.step"])),
            approver: Arc::new(No),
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

/// The line is written by the server's own tasks, a moment after the client is done.
async fn wait_for(line: &str) {
    for _ in 0..100 {
        if LINES.lock().unwrap().iter().any(|l| l.contains(line)) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no «{line}» in {:#?}", LINES.lock().unwrap());
}

#[tokio::test]
async fn an_opened_page_is_logged_with_the_phone_address() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir).await;
    reqwest::get(format!("http://{}/", server.local_addr))
        .await
        .unwrap();
    wait_for("page opened from 127.0.0.1").await;
}

#[tokio::test]
async fn a_missing_file_is_logged() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir).await;
    reqwest::get(format!("http://{}/nope.js", server.local_addr))
        .await
        .unwrap();
    wait_for("GET /nope.js from 127.0.0.1: 404").await;
}

#[tokio::test]
async fn a_connection_that_ends_before_any_request_is_logged() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir).await;
    let socket = tokio::net::TcpStream::connect(server.local_addr)
        .await
        .unwrap();
    let from = socket.local_addr().unwrap();
    drop(socket);
    wait_for(&format!("connection from {from} ended before any request")).await;
}

#[tokio::test]
async fn a_refused_phone_is_logged_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&dir).await;
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws", server.local_addr))
        .await
        .unwrap();
    wait_for("connection opened from 127.0.0.1").await;
    futures_util::SinkExt::send(
        &mut ws,
        tokio_tungstenite::tungstenite::Message::Binary(vec![9, 9].into()),
    )
    .await
    .unwrap();
    wait_for("closed: unknown handshake mode (4400)").await;
}
