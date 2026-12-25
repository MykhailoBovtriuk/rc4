use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use rc4_crypto::{Handshake, StaticKeypair, Transport};
use rc4_platform::Platform;
use rc4_proto::{ErrorCode, ErrorMsg, Language, Os, Outgoing, StatePush, Theme};
use tokio::sync::watch;

use crate::clock::Clock;
use crate::devices::DeviceStore;
use crate::pairing::PairingManager;
use crate::ratelimit::RateLimiter;

mod approval;
mod connected;
mod handshake;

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

/// How long the person has to type the computer's code on the phone.
pub const APPROVAL_TIMEOUT: Duration = Duration::from_secs(60);
pub const MAX_DEVICE_NAME_CHARS: usize = 64;
/// A phone that sends no command and does not reconnect for this long must scan the QR again.
pub const SESSION_TTL_MS: u64 = 8 * 3_600_000;
/// `last_seen` is written at most this often, so trackpad moves do not rewrite the file.
const TOUCH_EVERY_MS: u64 = 60_000;
const DEFAULT_DEVICE_NAME: &str = "Phone";

/// The computer shows the 4-digit code and the person types it on the phone, so only a phone
/// that shares this handshake (no one in the middle) can answer with the same code.
pub trait Approver: Send + Sync {
    /// Returns whether the phone must send `code` back; `false` accepts at once (tests only).
    fn show_code(&self, device_name: &str, code: &str) -> bool;
    fn finished(&self, _device_name: &str, _accepted: bool) {}
    fn connected(&self, _key: &[u8; 32], _device_name: &str) {}
    fn disconnected(&self, _key: &[u8; 32]) {}
    /// The person tapped «Disconnect» on the phone.
    fn forgotten(&self, _device_name: &str) {}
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
    pub language: watch::Receiver<Language>,
    pub theme: watch::Receiver<Theme>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionOutput {
    Send(Vec<u8>),
    Close(u16, &'static str),
}

enum State {
    Start,
    AwaitingXxFinal(Box<Handshake>),
    AwaitingCode {
        transport: Box<Transport>,
        phone: [u8; 32],
        name: String,
        code: String,
    },
    Connected {
        transport: Box<Transport>,
        device: [u8; 32],
        limiter: RateLimiter,
    },
    Closed,
}

pub struct Session {
    deps: SessionDeps,
    state: State,
    /// Actions whose failure is in the log already: a trackpad would fill it in a minute.
    logged: HashSet<&'static str>,
}

impl Session {
    pub fn new(deps: SessionDeps) -> Self {
        Self {
            deps,
            state: State::Start,
            logged: HashSet::new(),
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

    /// The phone has finished the handshake and the person has to type the computer's code on it.
    pub fn is_awaiting_code(&self) -> bool {
        matches!(self.state, State::AwaitingCode { .. })
    }

    /// Called by the server when nobody typed the code within [`APPROVAL_TIMEOUT`].
    pub fn approval_timed_out(&mut self) -> Vec<SessionOutput> {
        match std::mem::replace(&mut self.state, State::Closed) {
            State::AwaitingCode {
                mut transport,
                name,
                ..
            } => {
                self.deps.approver.finished(&name, false);
                let err = ErrorMsg::new(
                    None,
                    ErrorCode::PairingRejected,
                    "nobody confirmed the connection in time",
                );
                refuse(&mut transport, err, CLOSE_TIMEOUT, "approval timed out")
            }
            other => {
                self.state = other;
                Vec::new()
            }
        }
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
            State::AwaitingXxFinal(hs) => self.on_xx_final(*hs, frame),
            State::AwaitingCode {
                transport,
                phone,
                name,
                code,
            } => self.on_code(*transport, phone, &name, &code, frame),
            State::Connected {
                mut transport,
                device,
                mut limiter,
            } => {
                let out = self
                    .on_connected(&mut transport, &device, &mut limiter, frame)
                    .await;
                if matches!(out.last(), Some(SessionOutput::Close(..))) {
                    self.deps.approver.disconnected(&device);
                } else {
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
}

impl Drop for Session {
    fn drop(&mut self) {
        if let State::Connected { device, .. } = &self.state {
            self.deps.approver.disconnected(device);
        }
    }
}

fn send(transport: &mut Transport, m: &Outgoing) -> Vec<SessionOutput> {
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
    let mut out = send(transport, &Outgoing::Err(err));
    out.push(SessionOutput::Close(code, reason));
    out
}

fn close(code: u16, reason: &'static str) -> Vec<SessionOutput> {
    vec![SessionOutput::Close(code, reason)]
}
