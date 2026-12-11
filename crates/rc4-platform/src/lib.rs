#![forbid(unsafe_code)]

#[cfg(feature = "fake")]
pub mod fake;

use rc4_proto::{Action, ErrorCode, StatePush};
use tokio::sync::broadcast;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlatformError {
    #[error("permission `{0}` is not granted")]
    Permission(String),
    #[error("not supported on this system")]
    Unsupported,
    #[error("the system is busy")]
    Busy,
    #[error("internal error: {0}")]
    Internal(String),
}

pub fn to_error_code(e: &PlatformError) -> ErrorCode {
    match e {
        PlatformError::Permission(_) => ErrorCode::Permission,
        PlatformError::Unsupported => ErrorCode::Unsupported,
        PlatformError::Busy => ErrorCode::Busy,
        PlatformError::Internal(_) => ErrorCode::Internal,
    }
}

/// `execute` may block (OS calls); callers run it off the async executor.
pub trait Platform: Send + Sync + 'static {
    fn capabilities(&self) -> Vec<&'static str>;
    fn execute(&self, action: &Action) -> Result<(), PlatformError>;
    fn subscribe(&self) -> broadcast::Receiver<StatePush>;
    fn snapshot(&self) -> Vec<StatePush>;
    /// PNG served at `/icons/<appId>.png`; `None` answers 404.
    fn icon_png(&self, _app_id: &str) -> Option<Vec<u8>> {
        None
    }
}
