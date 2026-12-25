#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use rc4_core::clock::TestClock;
use rc4_core::devices::{DeviceRecord, DeviceStore, FileDeviceStore};
use rc4_core::pairing::PairingManager;
use rc4_core::session::{
    Approver, CLOSE_BAD_FRAME, CLOSE_PAIRING_FAILED, CLOSE_TIMEOUT, CLOSE_UNKNOWN_DEVICE, MODE_IK,
    MODE_XX, Session, SessionDeps, SessionOutput,
};
use rc4_crypto::{Handshake, Pattern, StaticKeypair, Transport, pairing_code};
use rc4_platform::fake::FakePlatform;
use rc4_proto::{Action, ErrorCode, Language, Os, Outgoing, OutgoingFrame, StatePush, Theme};
use tokio::sync::watch;

enum Answer {
    /// Accepts without a code, like `rc4 serve --auto-approve`.
    Auto,
    /// Shows the code on the computer; the phone must send it back.
    Code,
}

#[derive(Default)]
struct Seen {
    shown: Vec<(String, String)>,
    finished: Vec<(String, bool)>,
    connected: Vec<([u8; 32], String)>,
    disconnected: Vec<[u8; 32]>,
    forgotten: Vec<String>,
}

struct TestApprover(Answer, std::sync::Mutex<Seen>);

impl Approver for TestApprover {
    fn show_code(&self, device_name: &str, code: &str) -> bool {
        self.1
            .lock()
            .unwrap()
            .shown
            .push((device_name.to_string(), code.to_string()));
        matches!(self.0, Answer::Code)
    }

    fn finished(&self, device_name: &str, accepted: bool) {
        self.1
            .lock()
            .unwrap()
            .finished
            .push((device_name.to_string(), accepted));
    }

    fn connected(&self, key: &[u8; 32], device_name: &str) {
        self.1
            .lock()
            .unwrap()
            .connected
            .push((*key, device_name.to_string()));
    }

    fn disconnected(&self, key: &[u8; 32]) {
        self.1.lock().unwrap().disconnected.push(*key);
    }

    fn forgotten(&self, device_name: &str) {
        self.1
            .lock()
            .unwrap()
            .forgotten
            .push(device_name.to_string());
    }
}

struct Env {
    _dir: tempfile::TempDir,
    agent: Arc<StaticKeypair>,
    devices: Arc<FileDeviceStore>,
    pairing: Arc<PairingManager>,
    platform: Arc<FakePlatform>,
    approver: Arc<TestApprover>,
    clock: Arc<TestClock>,
    language: watch::Sender<Language>,
    theme: watch::Sender<Theme>,
}

impl Env {
    fn new(answer: Answer) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let clock = Arc::new(TestClock::new(1_000_000));
        Self {
            devices: Arc::new(FileDeviceStore::open(dir.path().join("devices.json")).unwrap()),
            _dir: dir,
            agent: Arc::new(StaticKeypair::generate()),
            pairing: Arc::new(PairingManager::new(clock.clone())),
            platform: Arc::new(FakePlatform::new(vec![
                "volume.step",
                "pointer.move",
                "not.real",
            ])),
            approver: Arc::new(TestApprover(answer, std::sync::Mutex::default())),
            clock,
            language: watch::Sender::new(Language::En),
            theme: watch::Sender::new(Theme::Dark),
        }
    }

    fn session(&self) -> Session {
        Session::new(SessionDeps {
            keypair: self.agent.clone(),
            devices: self.devices.clone(),
            pairing: self.pairing.clone(),
            platform: self.platform.clone(),
            approver: self.approver.clone(),
            clock: self.clock.clone(),
            agent_name: "desk".into(),
            os: Os::Macos,
            language: self.language.subscribe(),
            theme: self.theme.subscribe(),
        })
    }
}

fn framed(mode: u8, msg: &[u8]) -> Vec<u8> {
    let mut f = vec![mode];
    f.extend_from_slice(msg);
    f
}

fn sent(out: &[SessionOutput]) -> Vec<Vec<u8>> {
    out.iter()
        .filter_map(|o| match o {
            SessionOutput::Send(b) => Some(b.clone()),
            SessionOutput::Close(..) => None,
        })
        .collect()
}

fn close_code(out: &[SessionOutput]) -> Option<u16> {
    match out.last() {
        Some(SessionOutput::Close(code, _)) => Some(*code),
        _ => None,
    }
}

fn decode(t: &mut Transport, frames: &[Vec<u8>]) -> Vec<Outgoing> {
    frames
        .iter()
        .map(|f| {
            let json = t.decrypt(f).unwrap();
            serde_json::from_slice::<OutgoingFrame>(&json).unwrap().body
        })
        .collect()
}

struct Phone {
    keys: StaticKeypair,
    t: Option<Transport>,
}

impl Phone {
    fn new() -> Self {
        Self {
            keys: StaticKeypair::generate(),
            t: None,
        }
    }

    async fn pair(
        &mut self,
        s: &mut Session,
        agent_pk: [u8; 32],
        token: &str,
    ) -> (Vec<Outgoing>, Option<u16>, String) {
        let mut hs = Handshake::initiator(Pattern::Xx, &self.keys, None).unwrap();
        let out = s.on_frame(&framed(MODE_XX, &hs.write(b"").unwrap())).await;
        let msg2 = sent(&out);
        assert_eq!(msg2.len(), 1);
        let info: serde_json::Value = serde_json::from_slice(&hs.read(&msg2[0]).unwrap()).unwrap();
        assert_eq!(info["agentName"], "desk");
        assert_eq!(info["os"], "macos");
        assert_eq!(hs.remote_static(), Some(agent_pk));
        let payload = serde_json::json!({"token": token, "deviceName": "  Test phone  "});
        let msg3 = hs.write(payload.to_string().as_bytes()).unwrap();
        let (mut t, h) = hs.into_transport().unwrap();
        let out = s.on_frame(&msg3).await;
        let msgs = decode(&mut t, &sent(&out));
        self.t = Some(t);
        (msgs, close_code(&out), pairing_code(&h))
    }

    async fn send_code(&mut self, s: &mut Session, code: &str) -> (Vec<Outgoing>, Option<u16>) {
        let json = serde_json::json!({ "code": code }).to_string();
        self.send(s, &json).await
    }

    async fn reconnect(
        &mut self,
        s: &mut Session,
        agent_pk: [u8; 32],
    ) -> (Vec<Outgoing>, Option<u16>) {
        let mut hs = Handshake::initiator(Pattern::Ik, &self.keys, Some(agent_pk)).unwrap();
        let out = s.on_frame(&framed(MODE_IK, &hs.write(b"").unwrap())).await;
        if let Some(code) = close_code(&out) {
            return (vec![], Some(code));
        }
        let frames = sent(&out);
        hs.read(&frames[0]).unwrap();
        let (mut t, _) = hs.into_transport().unwrap();
        let msgs = decode(&mut t, &frames[1..]);
        self.t = Some(t);
        (msgs, None)
    }

    async fn send(&mut self, s: &mut Session, json: &str) -> (Vec<Outgoing>, Option<u16>) {
        let t = self.t.as_mut().unwrap();
        let out = s.on_frame(&t.encrypt(json.as_bytes()).unwrap()).await;
        (decode(t, &sent(&out)), close_code(&out))
    }
}

async fn paired(env: &Env) -> (Session, Phone) {
    let mut s = env.session();
    let mut phone = Phone::new();
    let offer = env.pairing.create_offer();
    let (msgs, close, _) = phone.pair(&mut s, env.agent.public, &offer.token_b64).await;
    assert_eq!(close, None, "{msgs:?}");
    (s, phone)
}

#[tokio::test]
async fn xx_pairing_ends_with_hello_and_snapshot() {
    let env = Env::new(Answer::Auto);
    let mut s = env.session();
    let mut phone = Phone::new();
    let offer = env.pairing.create_offer();
    let (msgs, close, code) = phone.pair(&mut s, env.agent.public, &offer.token_b64).await;
    assert_eq!(close, None);

    let Outgoing::Hello(hello) = &msgs[0] else {
        panic!("expected hello first, got {msgs:?}")
    };
    assert_eq!(hello.capabilities, vec!["volume.step", "pointer.move"]);
    assert_eq!(hello.host_name, "desk");
    assert!(matches!(msgs[1], Outgoing::State(_)), "{msgs:?}");

    assert_eq!(
        env.approver.1.lock().unwrap().shown,
        vec![("Test phone".to_string(), code)]
    );
    let device = env.devices.get(&phone.keys.public).unwrap();
    assert_eq!(device.name, "Test phone");
    assert!(s.is_connected());
}

#[tokio::test]
async fn phone_learns_the_chosen_language_and_theme_on_connect() {
    let env = Env::new(Answer::Auto);
    env.language.send_replace(Language::Uk);
    let (_, mut phone) = paired(&env).await;
    env.language.send_replace(Language::Nl);
    env.theme.send_replace(Theme::Light);
    let mut s = env.session();
    let (msgs, _) = phone.reconnect(&mut s, env.agent.public).await;
    assert!(msgs.contains(&Outgoing::State(StatePush::Language(Language::Nl))));
    assert!(msgs.contains(&Outgoing::State(StatePush::Theme(Theme::Light))));
}

#[tokio::test]
async fn wrong_token_gets_expired_error_and_4403() {
    let env = Env::new(Answer::Auto);
    env.pairing.create_offer();
    let mut s = env.session();
    let (msgs, close, _) = Phone::new()
        .pair(&mut s, env.agent.public, "AAAAAAAAAAAAAAAAAAAAAA")
        .await;
    assert!(matches!(&msgs[..], [Outgoing::Err(e)] if e.code == ErrorCode::PairingExpired));
    assert_eq!(close, Some(CLOSE_PAIRING_FAILED));
    assert_eq!(
        env.devices.list(),
        [] as [rc4_core::devices::DeviceRecord; 0]
    );
    assert_eq!(
        env.approver.1.lock().unwrap().shown,
        [] as [(std::string::String, std::string::String); 0]
    );
}

#[tokio::test]
async fn used_token_is_refused_on_a_second_phone() {
    let env = Env::new(Answer::Auto);
    let offer = env.pairing.create_offer();
    let mut first = env.session();
    Phone::new()
        .pair(&mut first, env.agent.public, &offer.token_b64)
        .await;
    let mut second = env.session();
    let (msgs, close, _) = Phone::new()
        .pair(&mut second, env.agent.public, &offer.token_b64)
        .await;
    assert!(matches!(&msgs[..], [Outgoing::Err(e)] if e.code == ErrorCode::PairingExpired));
    assert_eq!(close, Some(CLOSE_PAIRING_FAILED));
}

#[tokio::test]
async fn phone_typing_the_code_shown_on_the_computer_connects() {
    let env = Env::new(Answer::Code);
    let offer = env.pairing.create_offer();
    let mut s = env.session();
    let mut phone = Phone::new();
    let (msgs, close, code) = phone.pair(&mut s, env.agent.public, &offer.token_b64).await;
    assert!(msgs.is_empty(), "{msgs:?}");
    assert_eq!(close, None);
    assert!(s.is_awaiting_code());
    assert!(!s.is_handshaking());
    assert_eq!(
        env.devices.list(),
        [] as [rc4_core::devices::DeviceRecord; 0]
    );

    let (msgs, close) = phone.send_code(&mut s, &code).await;
    assert_eq!(close, None);
    assert!(matches!(msgs[0], Outgoing::Hello(_)), "{msgs:?}");
    assert!(s.is_connected());
    assert_eq!(
        env.devices.get(&phone.keys.public).unwrap().name,
        "Test phone"
    );
    assert_eq!(
        env.approver.1.lock().unwrap().finished,
        vec![("Test phone".to_string(), true)]
    );
}

#[tokio::test]
async fn wrong_code_gets_rejected_error_and_4403() {
    let env = Env::new(Answer::Code);
    let offer = env.pairing.create_offer();
    let mut s = env.session();
    let mut phone = Phone::new();
    let (_, _, code) = phone.pair(&mut s, env.agent.public, &offer.token_b64).await;
    let wrong = if code == "0000" { "1111" } else { "0000" };
    let (msgs, close) = phone.send_code(&mut s, wrong).await;
    assert!(matches!(&msgs[..], [Outgoing::Err(e)] if e.code == ErrorCode::PairingRejected));
    assert_eq!(close, Some(CLOSE_PAIRING_FAILED));
    assert_eq!(
        env.devices.list(),
        [] as [rc4_core::devices::DeviceRecord; 0]
    );
    assert_eq!(
        env.approver.1.lock().unwrap().finished,
        vec![("Test phone".to_string(), false)]
    );
}

#[tokio::test]
async fn anything_but_a_code_while_waiting_is_refused() {
    let env = Env::new(Answer::Code);
    let offer = env.pairing.create_offer();
    let mut s = env.session();
    let mut phone = Phone::new();
    phone.pair(&mut s, env.agent.public, &offer.token_b64).await;
    let (msgs, close) = phone.send(&mut s, r#"{"v":1,"type":"ping","t":1}"#).await;
    assert!(matches!(&msgs[..], [Outgoing::Err(e)] if e.code == ErrorCode::PairingRejected));
    assert_eq!(close, Some(CLOSE_PAIRING_FAILED));
}

#[tokio::test]
async fn approval_times_out_with_4408() {
    let env = Env::new(Answer::Code);
    let offer = env.pairing.create_offer();
    let mut s = env.session();
    let mut phone = Phone::new();
    phone.pair(&mut s, env.agent.public, &offer.token_b64).await;
    let out = s.approval_timed_out();
    let msgs = decode(phone.t.as_mut().unwrap(), &sent(&out));
    assert!(matches!(&msgs[..], [Outgoing::Err(e)] if e.code == ErrorCode::PairingRejected));
    assert_eq!(close_code(&out), Some(CLOSE_TIMEOUT));
    assert_eq!(
        env.session().approval_timed_out(),
        [] as [rc4_core::session::SessionOutput; 0]
    );
}

#[tokio::test]
async fn known_phone_reconnects_with_ik() {
    let env = Env::new(Answer::Auto);
    let (_, mut phone) = paired(&env).await;
    env.clock.advance(5_000);
    let mut s = env.session();
    let (msgs, close) = phone.reconnect(&mut s, env.agent.public).await;
    assert_eq!(close, None);
    assert!(matches!(msgs[0], Outgoing::Hello(_)), "{msgs:?}");
    assert_eq!(
        env.devices.get(&phone.keys.public).unwrap().last_seen,
        1_005_000
    );
}

#[tokio::test]
async fn unknown_phone_on_ik_gets_4401() {
    let env = Env::new(Answer::Auto);
    let mut s = env.session();
    let (_, close) = Phone::new().reconnect(&mut s, env.agent.public).await;
    assert_eq!(close, Some(CLOSE_UNKNOWN_DEVICE));
}

#[tokio::test]
async fn ik_against_a_replaced_agent_key_gets_4401() {
    let env = Env::new(Answer::Auto);
    let (_, mut phone) = paired(&env).await;
    let stale_agent_key = StaticKeypair::generate().public;
    let mut s = env.session();
    let (_, close) = phone.reconnect(&mut s, stale_agent_key).await;
    assert_eq!(close, Some(CLOSE_UNKNOWN_DEVICE));
}

#[tokio::test]
async fn volume_step_is_acked_and_executed() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let (msgs, close) = phone
        .send(
            &mut s,
            r#"{"v":1,"type":"cmd","id":7,"action":"volume.step","args":{"delta":0.05}}"#,
        )
        .await;
    assert_eq!(close, None);
    assert!(msgs.contains(&Outgoing::Ack { id: 7 }), "{msgs:?}");
    assert_eq!(
        env.platform.executed(),
        vec![Action::VolumeStep { delta: 0.05 }]
    );
}

#[tokio::test]
async fn platform_errors_are_mapped() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    env.platform
        .fail_next(rc4_platform::PlatformError::Permission(
            "accessibility".into(),
        ));
    let (msgs, _) = phone
        .send(
            &mut s,
            r#"{"v":1,"type":"cmd","id":3,"action":"media.next"}"#,
        )
        .await;
    assert!(
        matches!(&msgs[..], [Outgoing::Err(e)] if e.code == ErrorCode::Permission && e.id == Some(3)),
        "{msgs:?}"
    );
}

#[tokio::test]
async fn rate_limit_answers_with_errors_without_closing() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let mut limited = 0;
    for id in 0..25 {
        let cmd = format!(
            r#"{{"v":1,"type":"cmd","id":{id},"action":"volume.step","args":{{"delta":0.01}}}}"#
        );
        let (msgs, close) = phone.send(&mut s, &cmd).await;
        assert_eq!(close, None);
        limited += msgs
            .iter()
            .filter(|m| matches!(m, Outgoing::Err(e) if e.code == ErrorCode::RateLimit))
            .count();
    }
    assert!(limited >= 5, "{limited}");
    env.clock.advance(1_000);
    let (msgs, _) = phone
        .send(
            &mut s,
            r#"{"v":1,"type":"cmd","id":99,"action":"volume.step","args":{"delta":0.01}}"#,
        )
        .await;
    assert!(msgs.contains(&Outgoing::Ack { id: 99 }));
}

#[tokio::test]
async fn pointer_move_gets_no_ack() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let (msgs, _) = phone
        .send(
            &mut s,
            r#"{"v":1,"type":"cmd","action":"pointer.move","args":{"dx":1,"dy":2}}"#,
        )
        .await;
    assert!(msgs.is_empty(), "{msgs:?}");
    assert_eq!(env.platform.executed().len(), 1);
}

#[tokio::test]
async fn ping_gets_pong() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let (msgs, _) = phone.send(&mut s, r#"{"v":1,"type":"ping","t":42}"#).await;
    assert_eq!(msgs, vec![Outgoing::Pong { t: 42 }]);
}

#[tokio::test]
async fn bad_json_gets_an_error_not_a_close() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let (msgs, close) = phone.send(&mut s, "nope").await;
    assert_eq!(close, None);
    assert!(matches!(&msgs[..], [Outgoing::Err(e)] if e.code == ErrorCode::InvalidArgs));
}

#[tokio::test]
async fn session_forget_removes_the_device_and_closes_1000() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let (msgs, close) = phone
        .send(
            &mut s,
            r#"{"v":1,"type":"cmd","id":1,"action":"session.forget"}"#,
        )
        .await;
    assert_eq!(msgs, vec![Outgoing::Ack { id: 1 }]);
    assert_eq!(close, Some(1000));
    assert!(env.devices.get(&phone.keys.public).is_none());
    assert_eq!(env.platform.executed(), [] as [rc4_proto::Action; 0]);
    assert_eq!(env.approver.1.lock().unwrap().forgotten, vec!["Test phone"]);
}

#[tokio::test]
async fn garbage_before_the_handshake_closes_4400() {
    let env = Env::new(Answer::Auto);
    for frame in [&b"{\"v\":1}"[..], &[][..], &[MODE_XX][..]] {
        let mut s = env.session();
        let out = s.on_frame(frame).await;
        assert_eq!(close_code(&out), Some(CLOSE_BAD_FRAME), "{frame:?}");
    }
}

#[tokio::test]
async fn tampered_transport_frame_closes_4400() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let mut ct = phone
        .t
        .as_mut()
        .unwrap()
        .encrypt(br#"{"v":1,"type":"ping","t":1}"#)
        .unwrap();
    ct[0] ^= 1;
    assert_eq!(close_code(&s.on_frame(&ct).await), Some(CLOSE_BAD_FRAME));
}

#[tokio::test]
async fn state_is_pushed_only_once_connected() {
    let env = Env::new(Answer::Auto);
    let mut fresh = env.session();
    let state = rc4_proto::StatePush::Volume(rc4_proto::VolumeState {
        level: 0.5,
        muted: false,
    });
    assert!(fresh.push_state(&state).is_none());
    let (mut s, mut phone) = paired(&env).await;
    let frame = s.push_state(&state).unwrap();
    assert_eq!(
        decode(phone.t.as_mut().unwrap(), &[frame]),
        vec![Outgoing::State(state)]
    );
}

#[tokio::test]
async fn long_device_names_are_cut_to_64_chars() {
    let env = Env::new(Answer::Auto);
    let offer = env.pairing.create_offer();
    let mut s = env.session();
    let phone = StaticKeypair::generate();
    let mut hs = Handshake::initiator(Pattern::Xx, &phone, None).unwrap();
    let out = s.on_frame(&framed(MODE_XX, &hs.write(b"").unwrap())).await;
    hs.read(&sent(&out)[0]).unwrap();
    let payload = serde_json::json!({"token": offer.token_b64, "deviceName": "ж".repeat(100)});
    s.on_frame(&hs.write(payload.to_string().as_bytes()).unwrap())
        .await;
    let DeviceRecord { name, .. } = env.devices.get(&phone.public).unwrap();
    assert_eq!(name.chars().count(), 64);
}

#[tokio::test]
async fn connected_and_disconnected_are_reported() {
    let env = Env::new(Answer::Auto);
    let (s, phone) = paired(&env).await;
    drop(s);
    let mut s = env.session();
    let mut phone = phone;
    let (_, close) = phone.reconnect(&mut s, env.agent.public).await;
    assert_eq!(close, None);
    let pk = phone.keys.public;
    {
        let seen = env.approver.1.lock().unwrap();
        assert_eq!(
            seen.connected,
            vec![
                (pk, "Test phone".to_string()),
                (pk, "Test phone".to_string())
            ]
        );
        assert_eq!(seen.disconnected, vec![pk]);
    }
    drop(s);
    assert_eq!(env.approver.1.lock().unwrap().disconnected, vec![pk, pk]);
}

#[tokio::test]
async fn revoked_device_is_closed_with_4401() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    env.devices.remove(&phone.keys.public).unwrap();
    let (_, close) = phone
        .send(
            &mut s,
            r#"{"v":1,"type":"cmd","id":1,"action":"volume.step","args":{"delta":0.1}}"#,
        )
        .await;
    assert_eq!(close, Some(CLOSE_UNKNOWN_DEVICE));
    assert_eq!(env.platform.executed(), [] as [rc4_proto::Action; 0]);
}

#[tokio::test]
async fn closing_from_the_phone_side_reports_disconnected_once() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    let (_, close) = phone
        .send(
            &mut s,
            r#"{"v":1,"type":"cmd","id":2,"action":"session.forget"}"#,
        )
        .await;
    assert_eq!(close, Some(1000));
    drop(s);
    assert_eq!(
        env.approver.1.lock().unwrap().disconnected,
        vec![phone.keys.public]
    );
}

const HOUR: u64 = 3_600_000;

#[tokio::test]
async fn phone_idle_for_8_hours_must_pair_again() {
    let env = Env::new(Answer::Auto);
    let (s, mut phone) = paired(&env).await;
    drop(s);
    env.clock.advance(8 * HOUR + 1);
    let mut s = env.session();
    let (_, close) = phone.reconnect(&mut s, env.agent.public).await;
    assert_eq!(close, Some(CLOSE_UNKNOWN_DEVICE));
    assert!(env.devices.get(&phone.keys.public).is_none());
}

#[tokio::test]
async fn each_action_extends_the_8_hours() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    env.clock.advance(7 * HOUR);
    let cmd = r#"{"v":1,"type":"cmd","id":1,"action":"volume.step","args":{"delta":0.1}}"#;
    let (_, close) = phone.send(&mut s, cmd).await;
    assert_eq!(close, None);
    drop(s);
    env.clock.advance(7 * HOUR);
    let mut s = env.session();
    let (_, close) = phone.reconnect(&mut s, env.agent.public).await;
    assert_eq!(close, None);
}

#[tokio::test]
async fn a_session_left_open_expires_too() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    env.clock.advance(8 * HOUR + 1);
    let cmd = r#"{"v":1,"type":"cmd","id":1,"action":"volume.step","args":{"delta":0.1}}"#;
    let (_, close) = phone.send(&mut s, cmd).await;
    assert_eq!(close, Some(CLOSE_UNKNOWN_DEVICE));
    assert_eq!(env.platform.executed(), [] as [rc4_proto::Action; 0]);
}

#[tokio::test]
async fn pings_alone_do_not_extend_the_session() {
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    env.clock.advance(7 * HOUR);
    phone.send(&mut s, r#"{"v":1,"type":"ping","t":1}"#).await;
    env.clock.advance(HOUR + 1);
    let cmd = r#"{"v":1,"type":"cmd","id":1,"action":"volume.step","args":{"delta":0.1}}"#;
    let (_, close) = phone.send(&mut s, cmd).await;
    assert_eq!(close, Some(CLOSE_UNKNOWN_DEVICE));
}

static LOGGED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

struct Capture;

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        LOGGED.lock().unwrap().push(record.args().to_string());
    }
    fn flush(&self) {}
}

#[tokio::test]
async fn a_failing_action_is_logged_once_per_connection() {
    let _ = log::set_logger(&Capture);
    log::set_max_level(log::LevelFilter::Info);
    let env = Env::new(Answer::Auto);
    let (mut s, mut phone) = paired(&env).await;
    for _ in 0..3 {
        env.platform
            .fail_next(rc4_platform::PlatformError::Permission(
                "accessibility".into(),
            ));
        phone
            .send(
                &mut s,
                r#"{"v":1,"type":"cmd","id":3,"action":"media.prev"}"#,
            )
            .await;
    }
    let lines = LOGGED.lock().unwrap().clone();
    let failed: Vec<_> = lines
        .iter()
        .filter(|l| l.starts_with("media.prev from") && l.contains("failed"))
        .collect();
    assert_eq!(failed.len(), 1, "{lines:#?}");
}
