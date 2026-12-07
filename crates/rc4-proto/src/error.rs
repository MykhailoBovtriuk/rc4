use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    Permission,
    Unsupported,
    Busy,
    RateLimit,
    InvalidArgs,
    Internal,
    PairingRejected,
    PairingExpired,
    UnknownDevice,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Permission => "PERMISSION",
            Self::Unsupported => "UNSUPPORTED",
            Self::Busy => "BUSY",
            Self::RateLimit => "RATE_LIMIT",
            Self::InvalidArgs => "INVALID_ARGS",
            Self::Internal => "INTERNAL",
            Self::PairingRejected => "PAIRING_REJECTED",
            Self::PairingExpired => "PAIRING_EXPIRED",
            Self::UnknownDevice => "UNKNOWN_DEVICE",
        }
    }
}

/// `id` is always on the wire, as `null` when the request had none, so the
/// remote can tell an error about a specific command from a general one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, thiserror::Error)]
#[serde(rename_all = "camelCase")]
#[error("{}: {message}", code.as_str())]
pub struct ErrorMsg {
    pub id: Option<u32>,
    pub code: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
}

impl ErrorMsg {
    pub fn new(id: Option<u32>, code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            id,
            code,
            message: message.into(),
            permission: None,
        }
    }

    pub fn permission(
        id: Option<u32>,
        permission: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            permission: Some(permission.into()),
            ..Self::new(id, ErrorCode::Permission, message)
        }
    }
}
