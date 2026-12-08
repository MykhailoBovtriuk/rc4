#![forbid(unsafe_code)]

use std::future::Future;
use std::io::{BufRead, Write};
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::pin::Pin;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use clap::{Parser, Subcommand};
use qrcode::QrCode;
use qrcode::render::unicode::Dense1x2;
use rc4_core::clock::SystemClock;
use rc4_core::devices::FileDeviceStore;
use rc4_core::keystore::{FileKeyStore, KeyStore};
use rc4_core::pairing::PairingManager;
use rc4_core::session::{Approver, SessionDeps};
use rc4_platform::Platform;
use rc4_proto::Os;
use rc4_server::{AssetSource, RunningServer, ServerConfig};

#[derive(Parser)]
#[command(name = "rc4", version, about = "Control this computer from a phone")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the agent and print a QR code to pair a phone.
    Serve(ServeArgs),
}

#[derive(clap::Args)]
struct ServeArgs {
    /// Use a fake platform that only records actions (needs the `fake` build feature).
    #[arg(long)]
    fake: bool,
    /// Approve every pairing request without asking. For automated tests only.
    #[arg(long)]
    auto_approve: bool,
    /// Where the agent key and the device list live.
    #[arg(long)]
    data_dir: Option<PathBuf>,
    /// First port to try; the next nine are tried if it is busy.
    #[arg(long, default_value_t = 47800)]
    port: u16,
    /// Serve the web remote from this directory instead of the copy built into the binary.
    #[arg(long)]
    remote_dir: Option<PathBuf>,
    /// Address to listen on.
    #[arg(long, default_value_t = IpAddr::V4(Ipv4Addr::UNSPECIFIED))]
    bind: IpAddr,
}

#[tokio::main]
async fn main() -> ExitCode {
    let Command::Serve(args) = Cli::parse().command;
    match serve(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rc4: {e}");
            ExitCode::FAILURE
        }
    }
}

struct AutoApprover;

impl Approver for AutoApprover {
    fn approve<'a>(
        &'a self,
        device_name: &'a str,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        println!("Approved {device_name} automatically (code {code})");
        Box::pin(async { true })
    }
}

#[derive(Default)]
struct StdinApprover {
    one_at_a_time: tokio::sync::Mutex<()>,
}

impl Approver for StdinApprover {
    fn approve<'a>(
        &'a self,
        device_name: &'a str,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        Box::pin(async move {
            let _turn = self.one_at_a_time.lock().await;
            let prompt = format!("Connect {device_name}? Code {code} [y/N] ");
            tokio::task::spawn_blocking(move || {
                print!("{prompt}");
                let _ = std::io::stdout().flush();
                let mut line = String::new();
                if std::io::stdin().lock().read_line(&mut line).is_err() {
                    return false;
                }
                matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
            })
            .await
            .unwrap_or(false)
        })
    }
}

fn current_os() -> Os {
    if cfg!(target_os = "macos") {
        Os::Macos
    } else if cfg!(target_os = "windows") {
        Os::Windows
    } else {
        Os::Linux
    }
}

type PlatformParts = (Arc<dyn Platform>, Option<axum::Router>);

#[cfg(feature = "fake")]
fn fake_platform() -> PlatformParts {
    use rc4_platform::fake::FakePlatform;
    let fake = Arc::new(FakePlatform::new(rc4_proto::ALL_ACTIONS.to_vec()));
    let seen = fake.clone();
    let debug = axum::Router::new().route(
        "/debug/executed",
        axum::routing::get(move || {
            let names: Vec<&str> = seen.executed().iter().map(|a| a.name()).collect();
            async move { axum::Json(names) }
        }),
    );
    (fake, Some(debug))
}

#[cfg(not(feature = "fake"))]
fn fake_platform() -> PlatformParts {
    unreachable!("checked in serve")
}

async fn serve(args: ServeArgs) -> Result<(), String> {
    if !args.fake {
        return Err("there is no adapter for this OS yet; run with --fake".into());
    }
    if !cfg!(feature = "fake") {
        return Err("this build has no fake platform; rebuild with `--features fake`".into());
    }
    let (platform, extra_routes) = fake_platform();

    let data_dir = match args.data_dir {
        Some(d) => d,
        None => dirs::config_dir()
            .ok_or("no config directory on this system; pass --data-dir")?
            .join("rc4"),
    };
    std::fs::create_dir_all(&data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    let keypair = Arc::new(
        FileKeyStore::new(data_dir.join("agent.key"))
            .load_or_create()
            .map_err(|e| e.to_string())?,
    );
    let devices =
        Arc::new(FileDeviceStore::open(data_dir.join("devices.json")).map_err(|e| e.to_string())?);
    let pairing = Arc::new(PairingManager::new(Arc::new(SystemClock)));
    let approver: Arc<dyn Approver> = if args.auto_approve {
        eprintln!(
            "WARNING: --auto-approve accepts every phone that scans the QR. Use it only in tests."
        );
        Arc::new(AutoApprover)
    } else {
        Arc::new(StdinApprover::default())
    };
    let agent_name = gethostname::gethostname().to_string_lossy().into_owned();

    let assets = match args.remote_dir {
        Some(d) => AssetSource::Dir(d),
        None => AssetSource::Embedded,
    };
    let factory = {
        let (keypair, pairing) = (keypair.clone(), pairing.clone());
        move || SessionDeps {
            keypair: keypair.clone(),
            devices: devices.clone(),
            pairing: pairing.clone(),
            platform: platform.clone(),
            approver: approver.clone(),
            clock: Arc::new(SystemClock),
            agent_name: agent_name.clone(),
            os: current_os(),
        }
    };
    let last_port = args.port.saturating_add(9);
    let server = rc4_server::serve(ServerConfig {
        bind_ip: args.bind,
        port_range: args.port..=last_port,
        deps_factory: Arc::new(factory),
        assets,
        extra_routes,
    })
    .await
    .map_err(|e| e.to_string())?;

    println!("rc4 is listening on port {}", server.local_addr.port());
    let fingerprint = rc4_crypto::fingerprint(&keypair.public);
    let urls = server.lan_urls.clone();
    tokio::spawn(async move {
        loop {
            if pairing.active_offer().is_none() {
                let offer = pairing.create_offer();
                print_offer(&urls, &offer.token_b64, &fingerprint);
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });

    let RunningServer { shutdown, task, .. } = server;
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            let _ = shutdown.send(());
            Ok(())
        }
        res = task => match res {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e.to_string()),
            Err(e) => Err(e.to_string()),
        },
    }
}

fn print_offer(urls: &[String], token: &str, fingerprint: &str) {
    let full: Vec<String> = urls
        .iter()
        .map(|u| format!("{u}#pair={token}&k={fingerprint}"))
        .collect();
    let mut out = std::io::stdout().lock();
    if let Some(first) = full.first() {
        if let Ok(code) = QrCode::new(first.as_bytes()) {
            let _ = writeln!(
                out,
                "\n{}",
                code.render::<Dense1x2>().quiet_zone(true).build()
            );
        }
        let _ = writeln!(out, "Scan the QR with the phone camera, or open:");
        for u in &full {
            let _ = writeln!(out, "  {u}");
        }
        let _ = writeln!(out, "The code is valid for 2 minutes.");
        let _ = writeln!(out, "RC4_URL {first}");
    }
    let _ = out.flush();
}
