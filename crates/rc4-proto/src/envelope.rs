use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::action::Action;
use crate::error::{ErrorCode, ErrorMsg};
use crate::hello::Hello;
use crate::state::StatePush;
use crate::{MAX_MESSAGE_BYTES, PROTOCOL_VERSION};

/// Client → agent.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
#[schemars(rename = "IncomingBody")]
pub enum Incoming {
    Cmd {
        id: Option<u32>,
        #[serde(flatten)]
        action: Action,
    },
    Ping {
        t: u64,
    },
}

/// Agent → client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
#[schemars(rename = "OutgoingBody")]
pub enum Outgoing {
    Hello(Hello),
    Ack { id: u32 },
    Err(ErrorMsg),
    State(StatePush),
    Pong { t: u64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[schemars(rename = "Incoming")]
pub struct IncomingFrame {
    pub v: u16,
    #[serde(flatten)]
    pub body: Incoming,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "Outgoing")]
pub struct OutgoingFrame {
    pub v: u16,
    #[serde(flatten)]
    pub body: Outgoing,
}

#[derive(Serialize)]
struct OutgoingRef<'a> {
    v: u16,
    #[serde(flatten)]
    body: &'a Outgoing,
}

impl Outgoing {
    pub fn to_json(&self) -> String {
        serde_json::to_string(&OutgoingRef {
            v: PROTOCOL_VERSION,
            body: self,
        })
        .expect("outgoing messages have string keys and finite numbers")
    }
}

#[derive(Deserialize)]
struct RawIncoming {
    v: u16,
    #[serde(rename = "type")]
    kind: String,
    id: Option<u32>,
    action: Option<String>,
    args: Option<Value>,
    t: Option<u64>,
}

pub fn decode_incoming(bytes: &[u8]) -> Result<Incoming, ErrorMsg> {
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(ErrorMsg::new(
            None,
            ErrorCode::InvalidArgs,
            format!(
                "message is {} bytes, limit is {MAX_MESSAGE_BYTES}",
                bytes.len()
            ),
        ));
    }
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|e| ErrorMsg::new(None, ErrorCode::InvalidArgs, format!("not JSON: {e}")))?;
    let id = value
        .get("id")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok());
    let raw: RawIncoming = serde_json::from_value(value)
        .map_err(|e| ErrorMsg::new(id, ErrorCode::InvalidArgs, format!("bad envelope: {e}")))?;
    let id = raw.id;
    if raw.v != PROTOCOL_VERSION {
        return Err(ErrorMsg::new(
            id,
            ErrorCode::Unsupported,
            format!(
                "protocol version {} is not supported, expected {PROTOCOL_VERSION}",
                raw.v
            ),
        ));
    }
    match raw.kind.as_str() {
        "ping" => {
            let t = raw
                .t
                .ok_or_else(|| ErrorMsg::new(id, ErrorCode::InvalidArgs, "ping needs `t`"))?;
            Ok(Incoming::Ping { t })
        }
        "cmd" => {
            let name = raw
                .action
                .ok_or_else(|| ErrorMsg::new(id, ErrorCode::InvalidArgs, "cmd needs `action`"))?;
            let action = Action::parse(&name, raw.args)
                .map_err(|(code, message)| ErrorMsg::new(id, code, message))?;
            if id.is_none() && action.needs_ack() {
                return Err(ErrorMsg::new(
                    None,
                    ErrorCode::InvalidArgs,
                    format!("{name}: cmd needs an `id` to be acknowledged"),
                ));
            }
            Ok(Incoming::Cmd { id, action })
        }
        other => Err(ErrorMsg::new(
            id,
            ErrorCode::Unsupported,
            format!("unknown message type `{other}`"),
        )),
    }
}
