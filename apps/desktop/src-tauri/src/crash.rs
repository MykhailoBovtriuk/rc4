//! Start-up failures and panics go to a log file and to an error window, never to nowhere: a
//! release build on Windows has no console, so a silent exit leaves the person with nothing.

mod bridge;
pub mod dialog;
pub mod log;
pub mod running;

use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

/// The argument that makes a new copy of the app show the error window and nothing else.
pub const REPORT_ARG: &str = "--crash-report";

static REPORTED: AtomicBool = AtomicBool::new(false);

/// First thing in `main`: starts the log and catches every panic, on any thread.
pub fn install() {
    bridge::install();
    note(&format!(
        "rc4 {} starting on {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let location = info
            .location()
            .map_or_else(|| "unknown place".into(), ToString::to_string);
        note(&panic_text(
            thread.name().unwrap_or("unnamed"),
            &location,
            info.payload_as_str().unwrap_or("(no message)"),
            &std::backtrace::Backtrace::force_capture().to_string(),
        ));
        report();
        default(info);
    }));
}

/// One line at a time: lines come from every thread, and a full file is swapped in between.
pub fn note(text: &str) {
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(dir) = log::dir() {
        log::rotate(&dir);
        log::append(&dir, text);
    }
}

/// Something the person would otherwise never see failed: log it and show the error window.
pub fn fail(what: &str, error: &dyn Error) {
    note(&format!("{what}: {}", chain(error)));
    report();
}

pub fn fatal(what: &str, error: &dyn Error) -> ! {
    fail(what, error);
    std::process::exit(1);
}

/// The window opens in a new copy of the app: this one may be about to die, and on macOS a
/// dialog may only run on the main thread. Once per run, however many things fail.
fn report() {
    if REPORTED.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg(REPORT_ARG).spawn();
    }
}

fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

fn panic_text(thread: &str, location: &str, message: &str, backtrace: &str) -> String {
    format!("panic on thread '{thread}' at {location}: {message}\n{backtrace}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, thiserror::Error)]
    #[error("could not start the server")]
    struct Outer(#[source] std::io::Error);

    #[test]
    fn an_error_is_logged_with_every_cause() {
        let e = Outer(std::io::Error::other("port 47800 is taken"));
        assert_eq!(chain(&e), "could not start the server: port 47800 is taken");
    }

    #[test]
    fn a_panic_names_its_thread_and_place() {
        let text = panic_text("main", "src/a.rs:1:2", "boom", "  0: main");
        assert_eq!(
            text,
            "panic on thread 'main' at src/a.rs:1:2: boom\n  0: main"
        );
    }
}
