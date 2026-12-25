//! A file that exists while rc4 runs. Finding it at start means the previous run never got to
//! quit: a crash the panic hook cannot see, a forced quit, or the computer going off.

use std::path::Path;

const FILE: &str = "running";

/// Returns whether the previous run ended without quitting.
pub fn begin(data_dir: &Path) -> bool {
    let path = data_dir.join(FILE);
    let left_over = path.exists();
    if let Err(e) = std::fs::write(&path, "") {
        super::note(&format!("cannot mark that rc4 is running: {e}"));
    }
    left_over
}

pub fn end(data_dir: &Path) {
    let _ = std::fs::remove_file(data_dir.join(FILE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_run_that_never_quit_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!begin(dir.path()), "the first run ever");
        end(dir.path());
        assert!(!begin(dir.path()), "the run before quit");
        assert!(begin(dir.path()), "the run before did not");
    }
}
