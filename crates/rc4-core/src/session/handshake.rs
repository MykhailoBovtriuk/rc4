use rc4_crypto::{Handshake, Pattern, pairing_code};
use rc4_proto::{ErrorCode, ErrorMsg};
use serde::Deserialize;

use super::{
    CLOSE_BAD_FRAME, CLOSE_PAIRING_FAILED, CLOSE_UNKNOWN_DEVICE, DEFAULT_DEVICE_NAME,
    MAX_DEVICE_NAME_CHARS, MODE_IK, MODE_XX, Session, SessionOutput, State, close, refuse,
};
use crate::b64;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PairRequest {
    token: String,
    device_name: String,
}

impl Session {
    pub(super) fn on_first(&mut self, frame: &[u8]) -> Vec<SessionOutput> {
        let Some((&mode, msg)) = frame.split_first() else {
            return close(CLOSE_BAD_FRAME, "empty frame");
        };
        match mode {
            MODE_XX => self.start_xx(msg),
            MODE_IK => self.start_ik(msg),
            _ => close(CLOSE_BAD_FRAME, "unknown handshake mode"),
        }
    }

    pub(super) fn start_xx(&mut self, msg1: &[u8]) -> Vec<SessionOutput> {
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

    pub(super) fn on_xx_final(&mut self, mut hs: Handshake, msg3: &[u8]) -> Vec<SessionOutput> {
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
        if self.deps.approver.show_code(&name, &code) {
            self.state = State::AwaitingCode {
                transport: Box::new(transport),
                phone,
                name,
                code,
            };
            return Vec::new();
        }
        self.accept(transport, phone, &name)
    }

    pub(super) fn start_ik(&mut self, msg1: &[u8]) -> Vec<SessionOutput> {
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
        let Some(record) = self.deps.devices.get(&phone) else {
            return close(CLOSE_UNKNOWN_DEVICE, "unknown device");
        };
        if self.expired(&record) {
            let _ = self.deps.devices.remove(&phone);
            return close(CLOSE_UNKNOWN_DEVICE, "session expired");
        }
        let Ok(msg2) = hs.write(b"") else {
            return close(CLOSE_BAD_FRAME, "handshake failed");
        };
        let Ok((transport, _)) = hs.into_transport() else {
            return close(CLOSE_BAD_FRAME, "handshake failed");
        };
        let _ = self.deps.devices.touch(&phone, self.deps.clock.now_ms());
        self.connect(
            transport,
            phone,
            &record.name,
            vec![SessionOutput::Send(msg2)],
        )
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
