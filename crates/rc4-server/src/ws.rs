use std::time::Duration;

use axum::extract::State;
use axum::extract::connect_info::ConnectInfo;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::http::header::{HOST, ORIGIN};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use rc4_core::session::{APPROVAL_TIMEOUT, CLOSE_BAD_FRAME, CLOSE_TIMEOUT, Session, SessionOutput};
use tokio::time::{Instant, sleep_until};

use crate::pushes::Pushes;
use crate::routes::AppState;
use crate::watch::Peer;

pub const MAX_FRAME_BYTES: usize = 65_535;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(25);
const PHONE_GONE: &str = "the phone went away";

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
    ConnectInfo(Peer(peer)): ConnectInfo<Peer>,
    State(state): State<AppState>,
) -> Response {
    if !origin_allowed(&headers) {
        let origin = headers.get(ORIGIN);
        log::warn!("connection from {peer} refused: opened by another site ({origin:?})");
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.max_frame_size(MAX_FRAME_BYTES)
        .max_message_size(MAX_FRAME_BYTES)
        .on_failed_upgrade(move |e| log::warn!("connection from {peer} did not open: {e}"))
        .on_upgrade(move |socket| async move {
            log::info!("connection opened from {peer}");
            let why = run(socket, state).await;
            log::info!("connection from {peer} closed: {why}");
        })
}

/// Returns why, for the log.
async fn close(socket: &mut WebSocket, code: u16, reason: &'static str) -> String {
    let _ = socket
        .send(Message::Close(Some(CloseFrame {
            code,
            reason: reason.into(),
        })))
        .await;
    format!("{reason} ({code})")
}

/// Serves one phone until its connection ends, and returns why it did.
async fn run(mut socket: WebSocket, state: AppState) -> String {
    let deps = (state.deps_factory)();
    let mut pushes = Pushes::new(&deps);
    let mut session = Session::new(deps);
    let handshake_deadline = Instant::now() + HANDSHAKE_TIMEOUT;
    let mut last_frame = Instant::now();
    let mut code_deadline: Option<Instant> = None;

    loop {
        let deadline = next_deadline(&session, handshake_deadline, &mut code_deadline, last_frame);
        let ended = tokio::select! {
            msg = socket.recv() => {
                let msg = match msg {
                    Some(Ok(msg)) => msg,
                    Some(Err(e)) => return e.to_string(),
                    None => return PHONE_GONE.into(),
                };
                let ended = on_message(&mut socket, &mut session, msg).await;
                last_frame = Instant::now();
                ended
            }
            state = pushes.next() => match session.push_state(&state) {
                Some(frame) => send(&mut socket, frame).await,
                None => None,
            },
            () = sleep_until(deadline) => {
                return on_timeout(&mut socket, &mut session).await;
            }
        };
        if let Some(why) = ended {
            return why;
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

/// `Some` with the reason once the connection has ended.
async fn on_message(socket: &mut WebSocket, session: &mut Session, msg: Message) -> Option<String> {
    match msg {
        Message::Binary(bytes) => {
            let out = session.on_frame(&bytes).await;
            deliver(socket, out).await
        }
        Message::Text(_) => Some(close(socket, CLOSE_BAD_FRAME, "binary frames only").await),
        Message::Close(_) => Some("by the phone".into()),
        Message::Ping(_) | Message::Pong(_) => None,
    }
}

async fn on_timeout(socket: &mut WebSocket, session: &mut Session) -> String {
    if session.is_awaiting_code() {
        let out = session.approval_timed_out();
        return deliver(socket, out)
            .await
            .unwrap_or_else(|| "approval timed out".into());
    }
    let reason = if session.is_handshaking() {
        "handshake timed out"
    } else {
        "no frames"
    };
    close(socket, CLOSE_TIMEOUT, reason).await
}

async fn send(socket: &mut WebSocket, frame: Vec<u8>) -> Option<String> {
    let sent = socket.send(Message::Binary(frame.into())).await;
    sent.err().map(|e| e.to_string())
}

/// `Some` with the reason once the socket is closed or a send fails.
async fn deliver(socket: &mut WebSocket, out: Vec<SessionOutput>) -> Option<String> {
    for o in out {
        match o {
            SessionOutput::Send(frame) => {
                if let Some(why) = send(socket, frame).await {
                    return Some(why);
                }
            }
            SessionOutput::Close(code, reason) => return Some(close(socket, code, reason).await),
        }
    }
    None
}
