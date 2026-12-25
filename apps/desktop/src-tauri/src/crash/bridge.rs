//! Puts what the rc4 crates report through the `log` crate into the same file.

use log::{LevelFilter, Log, Metadata, Record};

struct Bridge;

/// Libraries log too (mDNS, HTTP, the web view); only rc4's own lines help the person.
fn ours(target: &str) -> bool {
    target.starts_with("rc4_")
}

fn line(record: &Record) -> String {
    match record.level() {
        log::Level::Info => record.args().to_string(),
        level => format!("{level}: {}", record.args()),
    }
}

impl Log for Bridge {
    fn enabled(&self, metadata: &Metadata) -> bool {
        ours(metadata.target())
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            super::note(&line(record));
        }
    }

    fn flush(&self) {}
}

pub fn install() {
    if log::set_logger(&Bridge).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_rc4_crates_are_written() {
        assert!(ours("rc4_server::ws"));
        assert!(!ours("mdns_sd::service_daemon"));
    }

    #[test]
    fn a_problem_says_so_and_plain_news_does_not() {
        let at = |level| {
            line(
                &Record::builder()
                    .level(level)
                    .args(format_args!("x"))
                    .build(),
            )
        };
        assert_eq!(at(log::Level::Info), "x");
        assert_eq!(at(log::Level::Warn), "WARN: x");
    }
}
