#![allow(clippy::unwrap_used)]
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use rc4_core::clock::SystemClock;
use rc4_core::devices::FileDeviceStore;
use rc4_core::pairing::PairingManager;
use rc4_core::session::{Approver, MODE_XX, SessionDeps};
use rc4_crypto::{Handshake, Pattern, StaticKeypair};
use rc4_platform::fake::FakePlatform;
use rc4_proto::{Language, Os, Outgoing, StatePush, Theme};
use rc4_server::{AssetSource, RunningServer, ServerConfig, serve};
use tokio::sync::watch;
use tokio_tungstenite::tungstenite::Message;

struct Yes;

impl Approver for Yes {
    fn show_code(&self, _: &str, _: &str) -> bool {
        false
    }
}

struct Env {
    _dir: tempfile::TempDir,
    server: RunningServer,
    pairing: Arc<PairingManager>,
    language: watch::Sender<Language>,
    theme: watch::Sender<Theme>,
}

async fn start() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let remote = dir.path().join("remote");
    std::fs::create_dir_all(&remote).unwrap();
    std::fs::write(
        remote.join("index.html"),
        "<!doctype html><html lang=\"en\" data-theme=\"dark\"><meta content=\"black-translucent\"><title>rc4</title></html>",
    )
    .unwrap();
    let keypair = Arc::new(StaticKeypair::generate());
    let devices = Arc::new(FileDeviceStore::open(dir.path().join("devices.json")).unwrap());
    let pairing = Arc::new(PairingManager::new(Arc::new(SystemClock)));
    let platform = Arc::new(FakePlatform::new(vec![]));
    let language = watch::Sender::new(Language::En);
    let theme = watch::Sender::new(Theme::Dark);
    let (offers, chosen, look) = (pairing.clone(), language.subscribe(), theme.subscribe());
    let server = serve(ServerConfig {
        bind_ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port_range: 0..=0,
        deps_factory: Arc::new(move || SessionDeps {
            keypair: keypair.clone(),
            devices: devices.clone(),
            pairing: offers.clone(),
            platform: platform.clone(),
            approver: Arc::new(Yes),
            clock: Arc::new(SystemClock),
            agent_name: "desk".into(),
            os: Os::Macos,
            language: chosen.clone(),
            theme: look.clone(),
        }),
        assets: AssetSource::Dir(remote),
        extra_routes: None,
    })
    .await
    .unwrap();
    Env {
        _dir: dir,
        server,
        pairing,
        language,
        theme,
    }
}

#[tokio::test]
async fn the_page_carries_the_language_and_theme_chosen_now() {
    let env = start().await;
    for (language, theme, attributes) in [
        (Language::En, Theme::Dark, r#"lang="en" data-theme="dark""#),
        (
            Language::Uk,
            Theme::Light,
            r#"lang="uk" data-theme="light""#,
        ),
    ] {
        env.language.send_replace(language);
        env.theme.send_replace(theme);
        let html = reqwest::get(format!("http://{}/", env.server.local_addr))
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(html.contains(&format!("<html {attributes}>")), "{html}");
        assert_eq!(html.contains("black-translucent"), theme == Theme::Dark);
    }
}

#[tokio::test]
async fn a_connected_phone_hears_about_a_new_language_and_theme_at_once() {
    let env = start().await;
    let (mut ws, _) =
        tokio_tungstenite::connect_async(format!("ws://{}/ws", env.server.local_addr))
            .await
            .unwrap();
    let mut hs = Handshake::initiator(Pattern::Xx, &StaticKeypair::generate(), None).unwrap();
    let mut first = vec![MODE_XX];
    first.extend(hs.write(b"").unwrap());
    ws.send(Message::binary(first)).await.unwrap();
    hs.read(&ws.next().await.unwrap().unwrap().into_data())
        .unwrap();
    let token = env.pairing.create_offer().token_b64;
    let request = serde_json::json!({"token": token, "deviceName": "Phone"}).to_string();
    ws.send(Message::binary(hs.write(request.as_bytes()).unwrap()))
        .await
        .unwrap();
    let (mut transport, _) = hs.into_transport().unwrap();

    let mut wait_for = async |wanted: StatePush| {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let frame = ws.next().await.unwrap().unwrap().into_data();
                let message = transport.decrypt(&frame).unwrap();
                if serde_json::from_slice::<Outgoing>(&message).unwrap()
                    == Outgoing::State(wanted.clone())
                {
                    return;
                }
            }
        })
        .await
        .unwrap();
    };
    wait_for(StatePush::Language(Language::En)).await;
    wait_for(StatePush::Theme(Theme::Dark)).await;
    env.language.send_replace(Language::Nl);
    wait_for(StatePush::Language(Language::Nl)).await;
    env.theme.send_replace(Theme::Light);
    wait_for(StatePush::Theme(Theme::Light)).await;
}
