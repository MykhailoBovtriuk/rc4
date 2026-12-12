#![allow(clippy::unwrap_used)]
//! Manual check on a Windows PC (used by check.ps1):
//! `probe.exe state`, `probe.exe watch 10`, `probe.exe icon chrome.exe out.png`,
//! `probe.exe run volume.set "{\"level\":0.3}"`

#[cfg(windows)]
fn main() {
    use rc4_platform::Platform;
    use rc4_platform_windows::WindowsPlatform;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let platform = WindowsPlatform::new();
    match args.first().map(String::as_str) {
        Some("state") => {
            println!("capabilities: {:?}", platform.capabilities());
            for s in platform.snapshot() {
                println!("{}", serde_json::to_string(&s).unwrap());
            }
        }
        Some("watch") => {
            let secs: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
            let mut rx = platform.subscribe();
            let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
            while std::time::Instant::now() < end {
                match rx.try_recv() {
                    Ok(s) => println!("{}", serde_json::to_string(&s).unwrap()),
                    Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
                }
            }
        }
        Some("icon") => match platform.icon_png(&args[1]) {
            Some(png) => {
                std::fs::write(&args[2], &png).unwrap();
                println!("{} bytes", png.len());
            }
            None => {
                eprintln!("no icon for {}", args[1]);
                std::process::exit(1);
            }
        },
        Some("run") => {
            let raw = args
                .get(2)
                .map(|s| serde_json::from_str(s).expect("args json"));
            let action = rc4_proto::Action::parse(&args[1], raw).expect("valid action");
            match platform.execute(&action) {
                Ok(()) => println!("ok"),
                Err(e) => {
                    println!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => eprintln!(
            "usage: probe state | watch <secs> | icon <appId> <out.png> | run <action> [json]"
        ),
    }
}

#[cfg(not(windows))]
fn main() {}
