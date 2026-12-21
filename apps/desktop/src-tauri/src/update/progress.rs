use serde::Serialize;

/// Where an update of the found version stands, as the settings window shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "phase")]
pub enum Progress {
    /// Found and offered, nothing started yet.
    #[default]
    Idle,
    Downloading {
        done: u64,
        total: Option<u64>,
    },
    /// Downloaded and checked; rc4 is about to restart.
    Installing,
    /// The last try failed; the log says why and the person may try again.
    Failed,
}

impl Progress {
    /// Takes the update for one download: false while another one is already running.
    pub fn start(&mut self) -> bool {
        if self.busy() {
            return false;
        }
        *self = Self::Downloading {
            done: 0,
            total: None,
        };
        true
    }

    pub fn busy(&self) -> bool {
        matches!(self, Self::Downloading { .. } | Self::Installing)
    }

    /// One more piece of the file arrived; `total` is the size the server announced, if any.
    pub fn advance(&mut self, chunk: usize, total: Option<u64>) {
        let before = match self {
            Self::Downloading { done, .. } => *done,
            _ => 0,
        };
        let chunk = u64::try_from(chunk).unwrap_or(u64::MAX);
        *self = Self::Downloading {
            done: before.saturating_add(chunk),
            total,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_starts_once_until_it_ends() {
        let mut p = Progress::default();
        assert!(p.start());
        assert!(
            !p.start(),
            "a second click must not start a second download"
        );
        p = Progress::Installing;
        assert!(!p.start());
        p = Progress::Failed;
        assert!(p.start(), "after a failure the person may try again");
    }

    #[test]
    fn pieces_add_up_with_the_announced_size() {
        let mut p = Progress::default();
        p.start();
        p.advance(300, Some(1000));
        p.advance(200, Some(1000));
        assert_eq!(
            p,
            Progress::Downloading {
                done: 500,
                total: Some(1000)
            }
        );
    }

    #[test]
    fn reads_as_a_tagged_object_for_the_window() {
        let p = Progress::Downloading {
            done: 5,
            total: None,
        };
        assert_eq!(
            serde_json::to_string(&p).unwrap(),
            r#"{"phase":"downloading","done":5,"total":null}"#
        );
        assert_eq!(
            serde_json::to_string(&Progress::Failed).unwrap(),
            r#"{"phase":"failed"}"#
        );
    }
}
