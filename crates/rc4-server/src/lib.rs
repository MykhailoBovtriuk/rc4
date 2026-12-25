#![forbid(unsafe_code)]

mod assets;
mod headers;
mod pushes;
mod routes;
mod watch;
mod ws;

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::ops::RangeInclusive;
use std::sync::Arc;

use rc4_core::session::SessionDeps;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

pub use assets::AssetSource;

pub const DEFAULT_PORTS: RangeInclusive<u16> = 47800..=47809;

pub type DepsFactory = Arc<dyn Fn() -> SessionDeps + Send + Sync>;

pub struct ServerConfig {
    pub bind_ip: IpAddr,
    pub port_range: RangeInclusive<u16>,
    pub deps_factory: DepsFactory,
    pub assets: AssetSource,
    pub extra_routes: Option<axum::Router>,
}

/// Dropping it, or sending on `shutdown`, stops the server.
pub struct RunningServer {
    pub local_addr: SocketAddr,
    pub lan_urls: Vec<String>,
    pub shutdown: oneshot::Sender<()>,
    pub task: tokio::task::JoinHandle<io::Result<()>>,
}

pub async fn bind_first(ip: IpAddr, ports: RangeInclusive<u16>) -> io::Result<TcpListener> {
    for port in ports.clone() {
        match TcpListener::bind((ip, port)).await {
            Ok(l) => return Ok(l),
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AddrInUse,
        format!(
            "ports {}–{} are all in use; close the program using them or pass another --port",
            ports.start(),
            ports.end()
        ),
    ))
}

pub async fn serve(cfg: ServerConfig) -> io::Result<RunningServer> {
    let listener = bind_first(cfg.bind_ip, cfg.port_range.clone()).await?;
    let local_addr = listener.local_addr()?;
    let app = routes::router(cfg.deps_factory, cfg.assets, cfg.extra_routes);
    let (shutdown, rx) = oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        let app = app.into_make_service_with_connect_info::<watch::Peer>();
        axum::serve(watch::WatchedListener(listener), app)
            .with_graceful_shutdown(async move {
                let _ = rx.await;
            })
            .await
    });
    Ok(RunningServer {
        local_addr,
        lan_urls: lan_urls(cfg.bind_ip, local_addr.port()),
        shutdown,
        task,
    })
}

pub fn lan_urls(bind_ip: IpAddr, port: u16) -> Vec<String> {
    let ips: Vec<IpAddr> = if bind_ip.is_unspecified() {
        if_addrs::get_if_addrs()
            .unwrap_or_default()
            .into_iter()
            .filter(|i| !i.is_loopback())
            .map(|i| i.ip())
            .filter(std::net::IpAddr::is_ipv4)
            .collect()
    } else {
        vec![bind_ip]
    };
    let ips = if ips.is_empty() {
        vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]
    } else {
        ips
    };
    ips.into_iter()
        .map(|ip| format!("http://{ip}:{port}/"))
        .collect()
}
