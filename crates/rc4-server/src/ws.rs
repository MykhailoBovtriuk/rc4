use std::time::Duration;

use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::http::header::{HOST, ORIGIN};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use rc4_core::session::{CLOSE_BAD_FRAME, CLOSE_TIMEOUT, Session, SessionOutput};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{Instant, sleep_until};

use crate::routes::AppState;

pub const MAX_FRAME_BYTES: usize = 65_535;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(25);

/// A page served from any other origin (a cross-site page, or DNS rebinding onto our IP) must
/// not reach the socket. Browsers always send `Origin` on WebSocket requests.
fn origin_allowed(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(ORIGIN) else {
        return true;
    };
    let Some(host) = headers.get(HOST).and_then(|h| h.to_str().ok()) else {
        return false;
    };
    origin.to_str().is_ok_and(|o| o == format!("http://{host}"))
}

pub(crate) async fn upgrade(
    ws: WebSocketUpgrade,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Response {
    if !origin_allowed(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.max_frame_size(MAX_FRAME_BYTES)
        .max_message_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| run(socket, state))
}

async fn close(socket: &mut WebSocket, code: u16, reason: &'static str) {
    let _ = socket
        .send(Message::Close(Some(CloseFrame {
            code,
            reason: reason.into(),
        })))
        .await;
}

async fn run(mut socket: WebSocket, state: AppState) {
    let deps = (state.deps_factory)();
    let mut states = Some(deps.platform.subscribe());
    let mut session = Session::new(deps);
    let handshake_deadline = Instant::now() + HANDSHAKE_TIMEOUT;
    let mut last_frame = Instant::now();

    loop {
        let deadline = if session.is_handshaking() {
            handshake_deadline
        } else {
            last_frame + IDLE_TIMEOUT
        };
        tokio::select! {
            msg = socket.recv() => {
                let Some(Ok(msg)) = msg else { return };
                last_frame = Instant::now();
                match msg {
                    Message::Binary(bytes) => {
                        let out = session.on_frame(&bytes).await;
                        last_frame = Instant::now();
                        for o in out {
                            match o {
                                SessionOutput::Send(frame) => {
                                    if socket.send(Message::Binary(frame.into())).await.is_err() {
                                        return;
                                    }
                                }
                                SessionOutput::Close(code, reason) => {
                                    close(&mut socket, code, reason).await;
                                    return;
                                }
                            }
                        }
                    }
                    Message::Text(_) => {
                        close(&mut socket, CLOSE_BAD_FRAME, "binary frames only").await;
                        return;
                    }
                    Message::Close(_) => return,
                    Message::Ping(_) | Message::Pong(_) => {}
                }
            }
            push = async {
                match states.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                match push {
                    Ok(s) => {
                        if let Some(frame) = session.push_state(&s)
                            && socket.send(Message::Binary(frame.into())).await.is_err()
                        {
                            return;
                        }
                    }
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => states = None,
                }
            }
            _ = sleep_until(deadline) => {
                let reason = if session.is_handshaking() { "handshake timed out" } else { "no frames" };
                close(&mut socket, CLOSE_TIMEOUT, reason).await;
                return;
            }
        }
    }
}
