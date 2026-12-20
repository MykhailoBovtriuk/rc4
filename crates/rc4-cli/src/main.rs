#![forbid(unsafe_code)]

use std::io::Write;
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use clap::{Parser, Subcommand};
use qrcode::QrCode;
use qrcode::render::unicode::Dense1x2;
use rc4_agent::{Agent, AgentConfig, AgentError};
use rc4_core::session::Approver;
use rc4_platform::Platform;
use rc4_proto::{Language, Theme};
use rc4_server::AssetSource;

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
    /// Without it the real adapter of this OS runs (macOS and Windows so far).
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
    /// Language of the remote on the phone.
    #[arg(long, default_value = "en", value_parser = ["uk", "nl", "en"])]
    language: String,
    /// Theme of the remote on the phone.
    #[arg(long, default_value = "dark", value_parser = ["dark", "light"])]
    theme: String,
    /// Address to listen on.
    #[arg(long, default_value_t = IpAddr::V4(Ipv4Addr::UNSPECIFIED))]
    bind: IpAddr,
}

fn main() -> ExitCode {
    let Command::Serve(args) = Cli::parse().command;
    #[cfg(target_os = "macos")]
    if !args.fake {
        let platform = mac_platform();
        std::thread::spawn(move || {
            let code = run(args, (platform, None));
            std::process::exit(i32::from(code != ExitCode::SUCCESS));
        });
        rc4_platform_macos::run_main_loop();
    }
    #[cfg(windows)]
    if !args.fake {
        let platform: Arc<dyn Platform> = Arc::new(rc4_platform_windows::WindowsPlatform::new());
        return run(args, (platform, None));
    }
    if !args.fake {
        eprintln!("rc4: there is no adapter for this OS yet; run with --fake");
        return ExitCode::FAILURE;
    }
    if !cfg!(feature = "fake") {
        eprintln!("rc4: this build has no fake platform; rebuild with `--features fake`");
        return ExitCode::FAILURE;
    }
    run(args, fake_platform())
}

fn run(args: ServeArgs, platform: PlatformParts) -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("rc4: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(serve(args, platform)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rc4: {e}");
            if matches!(e, AgentError::NoConfigDir) {
                eprintln!("rc4: pass --data-dir");
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_os = "macos")]
fn mac_platform() -> Arc<dyn Platform> {
    use rc4_platform_macos::MacPlatform;
    if !MacPlatform::accessibility_trusted() {
        eprintln!(
            "Accessibility is off: the trackpad, keys, media keys and lock will answer PERMISSION.\n\
             Turn it on for the app that runs rc4 in System Settings → Privacy & Security → \
             Accessibility, then try again (no restart needed)."
        );
        MacPlatform::request_accessibility();
    }
    Arc::new(MacPlatform::new())
}

struct AutoApprover;

impl Approver for AutoApprover {
    fn show_code(&self, device_name: &str, code: &str) -> bool {
        println!("Approved {device_name} automatically (code {code})");
        false
    }
}

struct TerminalApprover;

impl Approver for TerminalApprover {
    fn show_code(&self, device_name: &str, code: &str) -> bool {
        println!("{device_name} wants to connect. Type this code on the phone: {code}");
        true
    }

    fn finished(&self, device_name: &str, accepted: bool) {
        if accepted {
            println!("{device_name} connected.");
        } else {
            println!("{device_name} was refused: wrong code or no answer in time.");
        }
    }
}

type PlatformParts = (Arc<dyn Platform>, Option<axum::Router>);

#[cfg(feature = "fake")]
fn fake_platform() -> PlatformParts {
    use rc4_platform::fake::FakePlatform;
    let fake = Arc::new(FakePlatform::new(rc4_proto::ALL_ACTIONS.to_vec()));
    seed_demo_state(&fake);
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

/// Lets every remote screen be clicked through, and covered by the browser tests, without a real computer.
#[cfg(feature = "fake")]
fn seed_demo_state(fake: &rc4_platform::fake::FakePlatform) {
    use rc4_proto::{
        ActiveApp, AppInfo, AppKind, BrightnessState, DesktopState, NowPlaying, PowerState,
        StatePush,
    };
    let app = |app_id: &str, name: &str, kind: AppKind, active: bool| AppInfo {
        app_id: app_id.into(),
        name: name.into(),
        icon_url: None,
        active,
        kind,
    };
    fake.push(StatePush::Apps(vec![
        app("com.spotify.client", "Spotify", AppKind::Player, true),
        app("com.apple.Safari", "Safari", AppKind::Browser, false),
        app("com.apple.finder", "Finder", AppKind::Generic, false),
        app("com.apple.Notes", "Notes", AppKind::Generic, false),
    ]));
    fake.push(StatePush::ActiveApp(ActiveApp {
        app_id: "com.spotify.client".into(),
        name: "Spotify".into(),
        kind: AppKind::Player,
        actions: None,
    }));
    fake.push(StatePush::Brightness(Some(BrightnessState { level: 0.7 })));
    fake.push(StatePush::NowPlaying(NowPlaying {
        title: Some("Demo track".into()),
        artist: Some("rc4".into()),
        art_url: None,
        playing: true,
        position_ms: None,
    }));
    fake.push(StatePush::Desktop(DesktopState {
        current: Some(1),
        total: Some(3),
    }));
    fake.push(StatePush::Power(PowerState {
        locked: false,
        screen_on: true,
    }));
}

#[cfg(not(feature = "fake"))]
fn fake_platform() -> PlatformParts {
    unreachable!("checked in main")
}

async fn serve(args: ServeArgs, (platform, extra_routes): PlatformParts) -> Result<(), AgentError> {
    let data_dir = match args.data_dir {
        Some(d) => d,
        None => rc4_agent::default_data_dir()?,
    };
    let approver: Arc<dyn Approver> = if args.auto_approve {
        eprintln!(
            "WARNING: --auto-approve accepts every phone that scans the QR. Use it only in tests."
        );
        Arc::new(AutoApprover)
    } else {
        Arc::new(TerminalApprover)
    };
    let assets = match args.remote_dir {
        Some(d) => AssetSource::Dir(d),
        None => AssetSource::Embedded,
    };
    let agent = Arc::new(
        Agent::start(AgentConfig {
            ports: args.port..=args.port.saturating_add(9),
            bind: args.bind,
            assets,
            extra_routes,
            ..AgentConfig::new(data_dir, platform, approver)
        })
        .await?,
    );

    agent.set_language(match args.language.as_str() {
        "uk" => Language::Uk,
        "nl" => Language::Nl,
        _ => Language::En,
    });
    agent.set_theme(match args.theme.as_str() {
        "light" => Theme::Light,
        _ => Theme::Dark,
    });
    println!("rc4 is listening on port {}", agent.port());
    let printer = agent.clone();
    let offers = tokio::spawn(async move {
        loop {
            if printer.active_offer().is_none() {
                let offer = printer.create_offer();
                print_offer(&printer.pair_links(&offer));
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });

    let stop = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    let result = agent.run_until(stop).await;
    offers.abort();
    result
}

fn print_offer(full: &[String]) {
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
        for u in full {
            let _ = writeln!(out, "  {u}");
        }
        let _ = writeln!(out, "The code is valid for 2 minutes.");
        let _ = writeln!(out, "RC4_URL {first}");
    }
    let _ = out.flush();
}
