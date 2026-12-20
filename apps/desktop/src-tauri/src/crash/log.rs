//! The start-up log: plain lines in a file the person can find and send, even when no window
//! ever opened.

use std::io::Write as _;
use std::path::{Path, PathBuf};

pub const FILE: &str = "rc4.log";
const OLD_FILE: &str = "rc4.old.log";
const MAX_BYTES: u64 = 1024 * 1024;

/// `%LOCALAPPDATA%\rc4\logs` on Windows, `~/Library/Logs/rc4` on macOS; a test run with its own
/// data folder keeps its log there.
pub fn dir() -> Option<PathBuf> {
    if let Some(data) = std::env::var_os("RC4_DATA_DIR") {
        return Some(PathBuf::from(data).join("logs"));
    }
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir().map(|h| h.join("Library").join("Logs").join("rc4"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        dirs::data_local_dir().map(|d| d.join("rc4").join("logs"))
    }
}

/// Starts a new file once the old one passes 1 MB, keeping one previous file.
pub fn rotate(dir: &Path) {
    let path = dir.join(FILE);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, dir.join(OLD_FILE));
    }
}

pub fn append(dir: &Path, text: &str) {
    let _ = std::fs::create_dir_all(dir);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(FILE));
    if let Ok(mut file) = file {
        let now = jiff::Timestamp::now().strftime("%Y-%m-%d %H:%M:%S%.3fZ");
        let _ = writeln!(file, "{now} {text}");
    }
}

/// The last `n` lines of the log, for the error window.
pub fn tail(dir: &Path, n: usize) -> String {
    let text = std::fs::read(dir.join(FILE)).map_or_else(
        |_| String::new(),
        |b| String::from_utf8_lossy(&b).into_owned(),
    );
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_lines_with_a_time_and_reads_back_the_tail() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..5 {
            append(dir.path(), &format!("line {i}"));
        }
        let tail = tail(dir.path(), 2);
        let lines: Vec<&str> = tail.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].ends_with(" line 3"), "{tail}");
        assert!(lines[1].ends_with(" line 4"), "{tail}");
        assert!(lines[0].starts_with("20"), "a timestamp first: {tail}");
    }

    #[test]
    fn a_missing_log_has_an_empty_tail_and_append_creates_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let logs = dir.path().join("a").join("logs");
        assert_eq!(tail(&logs, 10), "");
        append(&logs, "hello");
        assert!(tail(&logs, 10).ends_with("hello"));
    }

    #[test]
    fn rotates_a_big_log_and_keeps_one_old_file() {
        let dir = tempfile::tempdir().unwrap();
        let big = vec![b'x'; usize::try_from(MAX_BYTES).unwrap() + 1];
        std::fs::write(dir.path().join(FILE), &big).unwrap();
        rotate(dir.path());
        assert!(!dir.path().join(FILE).exists());
        assert_eq!(
            std::fs::read(dir.path().join(OLD_FILE)).unwrap().len(),
            big.len()
        );
        append(dir.path(), "small");
        rotate(dir.path());
        assert!(dir.path().join(FILE).exists(), "a small log stays");
    }
}
