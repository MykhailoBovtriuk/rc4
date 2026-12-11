#![allow(clippy::unwrap_used)]
//! Manual check on a real Mac:
//! `cargo run -p rc4-platform-macos --example probe -- state`
//! `cargo run -p rc4-platform-macos --example probe -- watch 10`
//! `cargo run -p rc4-platform-macos --example probe -- icon com.apple.finder out.png`
//! `cargo run -p rc4-platform-macos --example probe -- run volume.set '{"level":0.3}'`

#[cfg(target_os = "macos")]
fn main() {
    use rc4_platform::Platform;
    use rc4_platform_macos::MacPlatform;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let platform = MacPlatform::new();
    println!("accessibility: {}", MacPlatform::accessibility_trusted());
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
            std::thread::spawn(move || {
                let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
                while std::time::Instant::now() < end {
                    match rx.try_recv() {
                        Ok(s) => println!("{}", serde_json::to_string(&s).unwrap()),
                        Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
                    }
                }
                std::process::exit(0);
            });
            rc4_platform_macos::run_main_loop();
        }
        Some("icon") => {
            let png = platform.icon_png(&args[1]).expect("no icon");
            std::fs::write(&args[2], &png).unwrap();
            println!("{} bytes", png.len());
        }
        Some("pos") => {
            let out = std::process::Command::new("/usr/bin/osascript")
                .args([
                    "-l",
                    "JavaScript",
                    "-e",
                    "ObjC.import('AppKit'); var p=$.NSEvent.mouseLocation; p.x+','+p.y",
                ])
                .output()
                .unwrap();
            println!("{}", String::from_utf8_lossy(&out.stdout).trim());
        }
        Some("prompt") => println!("trusted: {}", MacPlatform::request_accessibility()),
        Some("run") => {
            let raw = args
                .get(2)
                .map(|s| serde_json::from_str(s).expect("args json"));
            let action = rc4_proto::Action::parse(&args[1], raw).expect("valid action");
            println!("{:?}", platform.execute(&action));
            std::thread::sleep(std::time::Duration::from_millis(300));
            for s in platform.snapshot() {
                println!("{}", serde_json::to_string(&s).unwrap());
            }
        }
        _ => eprintln!(
            "usage: probe state | watch <secs> | icon <appId> <file> | prompt | run <action> [json]"
        ),
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
