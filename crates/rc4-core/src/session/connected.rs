use rc4_crypto::Transport;
use rc4_proto::{
    ALL_ACTIONS, Action, ErrorCode, ErrorMsg, Hello, Incoming, Outgoing, StatePush, decode_incoming,
};

use super::{
    CLOSE_BAD_FRAME, CLOSE_NORMAL, CLOSE_UNKNOWN_DEVICE, SESSION_TTL_MS, Session, SessionOutput,
    State, TOUCH_EVERY_MS, close, send,
};
use crate::devices::DeviceRecord;
use crate::dispatch;
use crate::ratelimit::RateLimiter;

impl Session {
    pub(super) fn connect(
        &mut self,
        mut transport: Transport,
        device: [u8; 32],
        name: &str,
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
        messages.push(Outgoing::State(StatePush::Language(
            *self.deps.language.borrow(),
        )));
        messages.push(Outgoing::State(StatePush::Theme(*self.deps.theme.borrow())));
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
        self.deps.approver.connected(&device, name);
        out
    }

    pub(super) async fn on_connected(
        &mut self,
        transport: &mut Transport,
        device: &[u8; 32],
        limiter: &mut RateLimiter,
        frame: &[u8],
    ) -> Vec<SessionOutput> {
        let Ok(plain) = transport.decrypt(frame) else {
            return close(CLOSE_BAD_FRAME, "frame failed to decrypt");
        };
        let Some(record) = self.deps.devices.get(device) else {
            return close(CLOSE_UNKNOWN_DEVICE, "device revoked");
        };
        if self.expired(&record) {
            let _ = self.deps.devices.remove(device);
            return close(CLOSE_UNKNOWN_DEVICE, "session expired");
        }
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
                    return self.forget(transport, device, &record, id);
                } else {
                    self.run(device, &record, id, &action).await
                }
            }
        };
        reply.map_or_default(|m| send(transport, &m))
    }

    fn forget(
        &self,
        transport: &mut Transport,
        device: &[u8; 32],
        record: &DeviceRecord,
        id: Option<u32>,
    ) -> Vec<SessionOutput> {
        if self.deps.devices.remove(device).is_err() {
            let err = ErrorMsg::new(id, ErrorCode::Internal, "could not forget");
            return send(transport, &Outgoing::Err(err));
        }
        self.deps.approver.forgotten(&record.name);
        let mut out = id.map_or_default(|id| send(transport, &Outgoing::Ack { id }));
        out.push(SessionOutput::Close(CLOSE_NORMAL, "device forgotten"));
        out
    }

    async fn run(
        &mut self,
        device: &[u8; 32],
        record: &DeviceRecord,
        id: Option<u32>,
        action: &Action,
    ) -> Option<Outgoing> {
        let now = self.deps.clock.now_ms();
        if now.saturating_sub(record.last_seen) >= TOUCH_EVERY_MS {
            let _ = self.deps.devices.touch(device, now);
        }
        match dispatch::execute(&self.deps.platform, id, action).await {
            Ok(()) => id
                .filter(|_| action.needs_ack())
                .map(|id| Outgoing::Ack { id }),
            Err(e) => {
                if self.logged.insert(action.name()) {
                    log::warn!(
                        "{} from {:?} failed: {} (logged once per connection)",
                        action.name(),
                        record.name,
                        e.message
                    );
                }
                Some(Outgoing::Err(e))
            }
        }
    }

    pub(super) fn expired(&self, record: &DeviceRecord) -> bool {
        self.deps.clock.now_ms().saturating_sub(record.last_seen) > SESSION_TTL_MS
    }
}
