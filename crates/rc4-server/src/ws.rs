use std::time::Duration;

use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::http::header::{HOST, ORIGIN};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use rc4_core::session::{APPROVAL_TIMEOUT, CLOSE_BAD_FRAME, CLOSE_TIMEOUT, Session, SessionOutput};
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
    let mut code_deadline: Option<Instant> = None;

    loop {
        let deadline = next_deadline(&session, handshake_deadline, &mut code_deadline, last_frame);
        let keep_going = tokio::select! {
            msg = socket.recv() => {
                let Some(Ok(msg)) = msg else { return };
                let keep_going = on_message(&mut socket, &mut session, msg).await;
                last_frame = Instant::now();
                keep_going
            }
            push = async {
                match states.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => match push {
                Ok(s) => match session.push_state(&s) {
                    Some(frame) => socket.send(Message::Binary(frame.into())).await.is_ok(),
                    None => true,
                },
                Err(RecvError::Lagged(_)) => true,
                Err(RecvError::Closed) => {
                    states = None;
                    true
                }
            },
            () = sleep_until(deadline) => {
                on_timeout(&mut socket, &mut session).await;
                false
            }
        };
        if !keep_going {
            return;
        }
    }
}

fn next_deadline(
    session: &Session,
    handshake_deadline: Instant,
    code_deadline: &mut Option<Instant>,
    last_frame: Instant,
) -> Instant {
    if session.is_handshaking() {
        return handshake_deadline;
    }
    if session.is_awaiting_code() {
        return *code_deadline.get_or_insert_with(|| Instant::now() + APPROVAL_TIMEOUT);
    }
    last_frame + IDLE_TIMEOUT
}

async fn on_message(socket: &mut WebSocket, session: &mut Session, msg: Message) -> bool {
    match msg {
        Message::Binary(bytes) => {
            let out = session.on_frame(&bytes).await;
            deliver(socket, out).await
        }
        Message::Text(_) => {
            close(socket, CLOSE_BAD_FRAME, "binary frames only").await;
            false
        }
        Message::Close(_) => false,
        Message::Ping(_) | Message::Pong(_) => true,
    }
}

async fn on_timeout(socket: &mut WebSocket, session: &mut Session) {
    if session.is_awaiting_code() {
        let out = session.approval_timed_out();
        deliver(socket, out).await;
        return;
    }
    let reason = if session.is_handshaking() {
        "handshake timed out"
    } else {
        "no frames"
    };
    close(socket, CLOSE_TIMEOUT, reason).await;
}

/// Returns false once the socket is closed or a send fails.
async fn deliver(socket: &mut WebSocket, out: Vec<SessionOutput>) -> bool {
    for o in out {
        match o {
            SessionOutput::Send(frame) => {
                if socket.send(Message::Binary(frame.into())).await.is_err() {
                    return false;
                }
            }
            SessionOutput::Close(code, reason) => {
                close(socket, code, reason).await;
                return false;
            }
        }
    }
    true
}
