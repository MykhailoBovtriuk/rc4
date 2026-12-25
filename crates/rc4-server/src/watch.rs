//! Tells the log who reached rc4 and who did not get through, so that a phone that cannot open
//! the page can be told apart from one whose connection something on the way cuts.

use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use axum::extract::connect_info::{ConnectInfo, Connected};
use axum::extract::{Extension, Request};
use axum::middleware::Next;
use axum::response::Response;
use axum::serve::{IncomingStream, Listener};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};

const MAX_PATH_CHARS: usize = 100;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Peer(pub SocketAddr);

pub(crate) struct WatchedListener(pub TcpListener);

impl Listener for WatchedListener {
    type Io = WatchedStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let (stream, peer) = Listener::accept(&mut self.0).await;
        let watched = WatchedStream {
            stream,
            peer,
            heard: false,
            error: None,
        };
        (watched, peer)
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.0.local_addr()
    }
}

impl Connected<IncomingStream<'_, WatchedListener>> for Peer {
    fn connect_info(stream: IncomingStream<'_, WatchedListener>) -> Self {
        Self(*stream.remote_addr())
    }
}

/// Remembers whether the other side ever said anything.
pub(crate) struct WatchedStream {
    stream: TcpStream,
    peer: SocketAddr,
    heard: bool,
    error: Option<io::Error>,
}

impl Drop for WatchedStream {
    fn drop(&mut self) {
        if self.heard {
            return;
        }
        let peer = self.peer;
        match &self.error {
            Some(e) => log::warn!("connection from {peer} ended before any request: {e}"),
            None => log::info!("connection from {peer} ended before any request"),
        }
    }
}

impl AsyncRead for WatchedStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buf.filled().len();
        let read = ready!(Pin::new(&mut self.stream).poll_read(cx, buf));
        self.heard |= buf.filled().len() > before;
        if let Err(e) = &read {
            self.error = Some(io::Error::new(e.kind(), e.to_string()));
        }
        Poll::Ready(read)
    }
}

impl AsyncWrite for WatchedStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(cx, buf)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

/// Browsers ask for these by themselves, and a 404 is the normal answer when there is no icon.
fn icon(path: &str) -> bool {
    path == "/favicon.ico" || path.starts_with("/icons/")
}

/// Logs the page itself and every refusal; the files the page loads would only be noise.
pub(crate) async fn requests(
    Extension(ConnectInfo(Peer(peer))): Extension<ConnectInfo<Peer>>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let path: String = req.uri().path().chars().take(MAX_PATH_CHARS).collect();
    let res = next.run(req).await;
    let (ip, status) = (peer.ip(), res.status());
    if path == "/" && status.is_success() {
        log::info!("page opened from {ip}");
    } else if (status.is_client_error() || status.is_server_error()) && !icon(&path) {
        log::warn!("{method} {path} from {ip}: {}", status.as_u16());
    }
    res
}
