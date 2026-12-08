use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use rc4_crypto::{Handshake, Pattern, StaticKeypair, Transport, pairing_code};
use rc4_platform::Platform;
use rc4_proto::{
    ALL_ACTIONS, Action, ErrorCode, ErrorMsg, Hello, Incoming, Os, Outgoing, StatePush,
    decode_incoming,
};
use serde::Deserialize;

use crate::b64;
use crate::clock::Clock;
use crate::devices::{DeviceRecord, DeviceStore};
use crate::dispatch;
use crate::pairing::PairingManager;
use crate::ratelimit::RateLimiter;

/// The first frame starts with one byte that picks the handshake; it is not part of the
/// Noise message.
pub const MODE_XX: u8 = 0x01;
pub const MODE_IK: u8 = 0x02;

pub const CLOSE_NORMAL: u16 = 1000;
pub const CLOSE_BAD_FRAME: u16 = 4400;
pub const CLOSE_UNKNOWN_DEVICE: u16 = 4401;
pub const CLOSE_PAIRING_FAILED: u16 = 4403;
pub const CLOSE_TIMEOUT: u16 = 4408;
pub const CLOSE_RATE_LIMITED: u16 = 4429;

pub const APPROVAL_TIMEOUT: Duration = Duration::from_secs(60);
pub const MAX_DEVICE_NAME_CHARS: usize = 64;
const DEFAULT_DEVICE_NAME: &str = "Phone";

pub trait Approver: Send + Sync {
    fn approve<'a>(
        &'a self,
        device_name: &'a str,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>>;
}

pub struct SessionDeps {
    pub keypair: Arc<StaticKeypair>,
    pub devices: Arc<dyn DeviceStore>,
    pub pairing: Arc<PairingManager>,
    pub platform: Arc<dyn Platform>,
    pub approver: Arc<dyn Approver>,
    pub clock: Arc<dyn Clock>,
    pub agent_name: String,
    pub os: Os,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionOutput {
    Send(Vec<u8>),
    Close(u16, &'static str),
}

enum State {
    Start,
    AwaitingXxFinal(Box<Handshake>),
    Connected {
        transport: Box<Transport>,
        device: [u8; 32],
        limiter: RateLimiter,
    },
    Closed,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PairRequest {
    token: String,
    device_name: String,
}

pub struct Session {
    deps: SessionDeps,
    state: State,
}

impl Session {
    pub fn new(deps: SessionDeps) -> Self {
        Self {
            deps,
            state: State::Start,
        }
    }

    pub fn is_connected(&self) -> bool {
        matches!(self.state, State::Connected { .. })
    }

    /// True until the phone has sent everything the handshake needs from it; the server applies
    /// the handshake timeout only while this holds.
    pub fn is_handshaking(&self) -> bool {
        matches!(self.state, State::Start | State::AwaitingXxFinal(_))
    }

    pub fn device_key(&self) -> Option<[u8; 32]> {
        match &self.state {
            State::Connected { device, .. } => Some(*device),
            _ => None,
        }
    }

    pub async fn on_frame(&mut self, frame: &[u8]) -> Vec<SessionOutput> {
        match std::mem::replace(&mut self.state, State::Closed) {
            State::Start => self.on_first(frame),
            State::AwaitingXxFinal(hs) => self.on_xx_final(*hs, frame).await,
            State::Connected {
                mut transport,
                device,
                mut limiter,
            } => {
                let out = self
                    .on_connected(&mut transport, &device, &mut limiter, frame)
                    .await;
                if !matches!(out.last(), Some(SessionOutput::Close(..))) {
                    self.state = State::Connected {
                        transport,
                        device,
                        limiter,
                    };
                }
                out
            }
            State::Closed => Vec::new(),
        }
    }

    pub fn push_state(&mut self, state: &StatePush) -> Option<Vec<u8>> {
        match &mut self.state {
            State::Connected { transport, .. } => transport
                .encrypt(Outgoing::State(state.clone()).to_json().as_bytes())
                .ok(),
            _ => None,
        }
    }

    fn on_first(&mut self, frame: &[u8]) -> Vec<SessionOutput> {
        let Some((&mode, msg)) = frame.split_first() else {
            return close(CLOSE_BAD_FRAME, "empty frame");
        };
        match mode {
            MODE_XX => self.start_xx(msg),
            MODE_IK => self.start_ik(msg),
            _ => close(CLOSE_BAD_FRAME, "unknown handshake mode"),
        }
    }

    fn start_xx(&mut self, msg1: &[u8]) -> Vec<SessionOutput> {
        let Ok(mut hs) = Handshake::responder(Pattern::Xx, &self.deps.keypair) else {
            return close(CLOSE_BAD_FRAME, "handshake setup failed");
        };
        if hs.read(msg1).is_err() {
            return close(CLOSE_BAD_FRAME, "bad handshake message");
        }
        let info = serde_json::json!({
            "agentName": self.deps.agent_name,
            "os": self.deps.os,
        });
        match hs.write(info.to_string().as_bytes()) {
            Ok(msg2) => {
                self.state = State::AwaitingXxFinal(Box::new(hs));
                vec![SessionOutput::Send(msg2)]
            }
            Err(_) => close(CLOSE_BAD_FRAME, "handshake failed"),
        }
    }

    async fn on_xx_final(&mut self, mut hs: Handshake, msg3: &[u8]) -> Vec<SessionOutput> {
        let Ok(payload) = hs.read(msg3) else {
            return close(CLOSE_BAD_FRAME, "bad handshake message");
        };
        let (Some(phone), Ok((mut transport, hash))) = (hs.remote_static(), hs.into_transport())
        else {
            return close(CLOSE_BAD_FRAME, "handshake failed");
        };
        let Ok(req) = serde_json::from_slice::<PairRequest>(&payload) else {
            return close(CLOSE_BAD_FRAME, "bad pairing request");
        };

        let token = b64::decode(&req.token).unwrap_or_default();
        if self.deps.pairing.redeem(&token).is_err() {
            let err = ErrorMsg::new(
                None,
                ErrorCode::PairingExpired,
                "the pairing code has expired",
            );
            return refuse(
                &mut transport,
                err,
                CLOSE_PAIRING_FAILED,
                "pairing token refused",
            );
        }

        let name = device_name(&req.device_name);
        let code = pairing_code(&hash);
        let approved =
            tokio::time::timeout(APPROVAL_TIMEOUT, self.deps.approver.approve(&name, &code)).await;
        match approved {
            Ok(true) => {}
            Ok(false) => {
                let err = ErrorMsg::new(
                    None,
                    ErrorCode::PairingRejected,
                    "the computer declined the connection",
                );
                return refuse(
                    &mut transport,
                    err,
                    CLOSE_PAIRING_FAILED,
                    "pairing declined",
                );
            }
            Err(_) => {
                let err = ErrorMsg::new(
                    None,
                    ErrorCode::PairingRejected,
                    "nobody confirmed the connection in time",
                );
                return refuse(&mut transport, err, CLOSE_TIMEOUT, "approval timed out");
            }
        }

        let now = self.deps.clock.now_ms();
        let record = DeviceRecord {
            public_key: phone,
            name,
            added_at: now,
            last_seen: now,
        };
        if self.deps.devices.add(record).is_err() {
            let err = ErrorMsg::new(None, ErrorCode::Internal, "could not save the device");
            return refuse(
                &mut transport,
                err,
                CLOSE_PAIRING_FAILED,
                "device store failed",
            );
        }
        self.connect(transport, phone, Vec::new())
    }

    fn start_ik(&mut self, msg1: &[u8]) -> Vec<SessionOutput> {
        let Ok(mut hs) = Handshake::responder(Pattern::Ik, &self.deps.keypair) else {
            return close(CLOSE_BAD_FRAME, "handshake setup failed");
        };
        // A phone holding a key of a previous agent identity fails here too; it must fall back
        // to QR pairing, so this is "unknown device", not "bad frame".
        if hs.read(msg1).is_err() {
            return close(CLOSE_UNKNOWN_DEVICE, "unknown device");
        }
        let Some(phone) = hs.remote_static() else {
            return close(CLOSE_UNKNOWN_DEVICE, "unknown device");
        };
        if self.deps.devices.get(&phone).is_none() {
            return close(CLOSE_UNKNOWN_DEVICE, "unknown device");
        }
        let Ok(msg2) = hs.write(b"") else {
            return close(CLOSE_BAD_FRAME, "handshake failed");
        };
        let Ok((transport, _)) = hs.into_transport() else {
            return close(CLOSE_BAD_FRAME, "handshake failed");
        };
        let _ = self.deps.devices.touch(&phone, self.deps.clock.now_ms());
        self.connect(transport, phone, vec![SessionOutput::Send(msg2)])
    }

    fn connect(
        &mut self,
        mut transport: Transport,
        device: [u8; 32],
        mut out: Vec<SessionOutput>,
    ) -> Vec<SessionOutput> {
        let platform_caps = self.deps.platform.capabilities();
        let hello = Outgoing::Hello(Hello {
            agent_version: env!("CARGO_PKG_VERSION").to_string(),
            os: self.deps.os,
            host_name: self.deps.agent_name.clone(),
            desktop_env: None,
            capabilities: platform_caps
                .into_iter()
                .filter(|c| ALL_ACTIONS.contains(c))
                .map(str::to_string)
                .collect(),
        });
        let mut messages = vec![hello];
        messages.extend(
            self.deps
                .platform
                .snapshot()
                .into_iter()
                .map(Outgoing::State),
        );
        for m in messages {
            match transport.encrypt(m.to_json().as_bytes()) {
                Ok(frame) => out.push(SessionOutput::Send(frame)),
                Err(_) => return close(CLOSE_BAD_FRAME, "message too large"),
            }
        }
        self.state = State::Connected {
            transport: Box::new(transport),
            device,
            limiter: RateLimiter::new(self.deps.clock.clone()),
        };
        out
    }

    async fn on_connected(
        &mut self,
        transport: &mut Transport,
        device: &[u8; 32],
        limiter: &mut RateLimiter,
        frame: &[u8],
    ) -> Vec<SessionOutput> {
        let Ok(plain) = transport.decrypt(frame) else {
            return close(CLOSE_BAD_FRAME, "frame failed to decrypt");
        };
        let reply = match decode_incoming(&plain) {
            Err(e) => Some(Outgoing::Err(e)),
            Ok(Incoming::Ping { t }) => Some(Outgoing::Pong { t }),
            Ok(Incoming::Cmd { id, action }) => {
                if !limiter.allow(action.name()) {
                    Some(Outgoing::Err(ErrorMsg::new(
                        id,
                        ErrorCode::RateLimit,
                        "too many commands",
                    )))
                } else if action == Action::SessionForget {
                    let mut out = Vec::new();
                    if self.deps.devices.remove(device).is_err() {
                        let err = ErrorMsg::new(id, ErrorCode::Internal, "could not forget");
                        out.extend(send(transport, Outgoing::Err(err)));
                        return out;
                    }
                    if let Some(id) = id {
                        out.extend(send(transport, Outgoing::Ack { id }));
                    }
                    out.push(SessionOutput::Close(CLOSE_NORMAL, "device forgotten"));
                    return out;
                } else {
                    match dispatch::execute(&self.deps.platform, id, &action).await {
                        Ok(()) => id
                            .filter(|_| action.needs_ack())
                            .map(|id| Outgoing::Ack { id }),
                        Err(e) => Some(Outgoing::Err(e)),
                    }
                }
            }
        };
        reply.map(|m| send(transport, m)).unwrap_or_default()
    }
}

fn device_name(raw: &str) -> String {
    let name: String = raw.trim().chars().take(MAX_DEVICE_NAME_CHARS).collect();
    let name = name.trim_end().to_string();
    if name.is_empty() {
        DEFAULT_DEVICE_NAME.to_string()
    } else {
        name
    }
}

fn send(transport: &mut Transport, m: Outgoing) -> Vec<SessionOutput> {
    match transport.encrypt(m.to_json().as_bytes()) {
        Ok(frame) => vec![SessionOutput::Send(frame)],
        Err(_) => Vec::new(),
    }
}

fn refuse(
    transport: &mut Transport,
    err: ErrorMsg,
    code: u16,
    reason: &'static str,
) -> Vec<SessionOutput> {
    let mut out = send(transport, Outgoing::Err(err));
    out.push(SessionOutput::Close(code, reason));
    out
}

fn close(code: u16, reason: &'static str) -> Vec<SessionOutput> {
    vec![SessionOutput::Close(code, reason)]
}
