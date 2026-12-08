use std::sync::Arc;
use std::time::Duration;

use rc4_platform::{Platform, to_error_code};
use rc4_proto::{Action, ErrorCode, ErrorMsg};

pub const EXECUTE_TIMEOUT: Duration = Duration::from_secs(2);

/// Platform calls may block on the OS, so they run on the blocking pool. A call that outlives
/// the timeout keeps running there; the phone gets `BUSY` instead of waiting.
pub async fn execute(
    platform: &Arc<dyn Platform>,
    id: Option<u32>,
    action: &Action,
) -> Result<(), ErrorMsg> {
    let platform = platform.clone();
    let owned = action.clone();
    let task = tokio::task::spawn_blocking(move || platform.execute(&owned));
    match tokio::time::timeout(EXECUTE_TIMEOUT, task).await {
        Ok(Ok(Ok(()))) => Ok(()),
        Ok(Ok(Err(e))) => Err(match &e {
            rc4_platform::PlatformError::Permission(p) => {
                ErrorMsg::permission(id, p.clone(), e.to_string())
            }
            _ => ErrorMsg::new(id, to_error_code(&e), e.to_string()),
        }),
        Ok(Err(_)) => Err(ErrorMsg::new(
            id,
            ErrorCode::Internal,
            "platform call panicked",
        )),
        Err(_) => Err(ErrorMsg::new(
            id,
            ErrorCode::Busy,
            "the system did not answer in time",
        )),
    }
}
