use rc4_crypto::Transport;
use rc4_proto::{ErrorCode, ErrorMsg};
use serde::Deserialize;

use super::{CLOSE_BAD_FRAME, CLOSE_PAIRING_FAILED, Session, SessionOutput, close, refuse};
use crate::devices::DeviceRecord;

#[derive(Deserialize)]
struct CodeReply {
    code: String,
}

impl Session {
    pub(super) fn on_code(
        &mut self,
        mut transport: Transport,
        phone: [u8; 32],
        name: &str,
        code: &str,
        frame: &[u8],
    ) -> Vec<SessionOutput> {
        let Ok(plain) = transport.decrypt(frame) else {
            return close(CLOSE_BAD_FRAME, "frame failed to decrypt");
        };
        let typed = serde_json::from_slice::<CodeReply>(&plain)
            .ok()
            .map(|r| r.code);
        if typed.as_deref() != Some(code) {
            self.deps.approver.finished(name, false);
            let err = ErrorMsg::new(None, ErrorCode::PairingRejected, "the code does not match");
            return refuse(
                &mut transport,
                err,
                CLOSE_PAIRING_FAILED,
                "wrong pairing code",
            );
        }
        self.deps.approver.finished(name, true);
        self.accept(transport, phone, name)
    }

    pub(super) fn accept(
        &mut self,
        mut transport: Transport,
        phone: [u8; 32],
        name: &str,
    ) -> Vec<SessionOutput> {
        let now = self.deps.clock.now_ms();
        let record = DeviceRecord {
            public_key: phone,
            name: name.to_owned(),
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
        self.connect(transport, phone, name, Vec::new())
    }
}
