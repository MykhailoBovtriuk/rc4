use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

use semver::Version;
use serde::{Deserialize, Serialize};

const DAY: Duration = Duration::from_hours(24);
const RETRY: Duration = Duration::from_mins(10);

/// Wall-clock time: timers stop while the computer sleeps, and then «once a day» would drift.
#[derive(Debug, Default)]
pub struct Clock {
    last: Option<Check>,
}

#[derive(Debug)]
struct Check {
    at: SystemTime,
    beta: bool,
    ok: bool,
}

impl Clock {
    pub fn due(&self, now: SystemTime, beta: bool) -> bool {
        let Some(last) = &self.last else {
            return true;
        };
        let pause = if last.ok { DAY } else { RETRY };
        last.beta != beta
            || now
                .duration_since(last.at)
                .map_or(true, |passed| passed >= pause)
    }

    pub fn checked(&mut self, at: SystemTime, beta: bool, ok: bool) {
        self.last = Some(Check { at, beta, ok });
    }
}

/// What must survive a restart, so that nobody is told twice and no version is installed twice.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    pub notified: Option<Version>,
    pub attempted: Option<Version>,
    /// «Skip this version»: never offered again; a newer one is.
    pub skipped: Option<Version>,
    /// The installed update already said «Updated to X».
    pub greeted: Option<Version>,
}

impl Memory {
    /// A missing or damaged file only means one more notification.
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        std::fs::write(path, serde_json::to_vec_pretty(self)?)
    }
}

/// This build is the update rc4 installed itself, and nobody was told yet.
pub fn just_updated(memory: &Memory, current: &Version) -> bool {
    memory.attempted.as_ref() == Some(current) && memory.greeted.as_ref() != Some(current)
}

/// «Check for updates» by hand: the person wants to see the skipped version again.
pub fn unskip(memory: &mut Memory, found: &Version) -> bool {
    let was = memory.skipped.as_ref() == Some(found);
    if was {
        memory.skipped = None;
    }
    was
}

/// What a check found, minus the version the person chose to skip.
pub fn offered(found: Option<Version>, memory: &Memory) -> Option<Version> {
    found.filter(|v| memory.skipped.as_ref() != Some(v))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Wait,
    Notify,
    Install,
}

pub struct Situation<'a> {
    pub auto: bool,
    /// No phone connected and no window open: a restart bothers nobody.
    pub idle: bool,
    /// The version whose download failed since the last check.
    pub failed: Option<&'a Version>,
}

pub fn next_step(found: &Version, memory: &Memory, now: &Situation<'_>) -> Step {
    let tried = memory.attempted.as_ref() == Some(found) || now.failed == Some(found);
    if now.auto && !tried {
        return if now.idle { Step::Install } else { Step::Wait };
    }
    if memory.notified.as_ref() == Some(found) {
        Step::Wait
    } else {
        Step::Notify
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: SystemTime = SystemTime::UNIX_EPOCH;

    fn after(secs: u64) -> SystemTime {
        START + Duration::from_secs(1_000_000 + secs)
    }

    fn v(s: &str) -> Version {
        s.parse().unwrap()
    }

    #[test]
    fn checks_at_launch_then_once_a_day() {
        let mut c = Clock::default();
        assert!(c.due(after(0), false));
        c.checked(after(0), false, true);
        assert!(!c.due(after(86_399), false));
        assert!(c.due(after(86_400), false));
    }

    #[test]
    fn without_internet_tries_again_in_ten_minutes() {
        let mut c = Clock::default();
        c.checked(after(0), false, false);
        assert!(!c.due(after(599), false));
        assert!(c.due(after(600), false));
    }

    #[test]
    fn a_changed_channel_or_a_clock_moved_back_checks_at_once() {
        let mut c = Clock::default();
        c.checked(after(100), false, true);
        assert!(c.due(after(101), true));
        assert!(c.due(after(0), false));
    }

    fn step(auto: bool, idle: bool, memory: &Memory) -> Step {
        next_step(
            &v("0.2.0"),
            memory,
            &Situation {
                auto,
                idle,
                failed: None,
            },
        )
    }

    #[test]
    fn auto_off_tells_once_per_version() {
        let mut m = Memory::default();
        assert_eq!(step(false, true, &m), Step::Notify);
        m.notified = Some(v("0.1.9"));
        assert_eq!(step(false, true, &m), Step::Notify);
        m.notified = Some(v("0.2.0"));
        assert_eq!(step(false, true, &m), Step::Wait);
    }

    #[test]
    fn auto_on_installs_only_when_idle() {
        let m = Memory::default();
        assert_eq!(step(true, false, &m), Step::Wait);
        assert_eq!(step(true, true, &m), Step::Install);
    }

    #[test]
    fn a_version_is_never_installed_twice() {
        let mut m = Memory {
            attempted: Some(v("0.2.0")),
            ..Memory::default()
        };
        assert_eq!(step(true, true, &m), Step::Notify);
        m.notified = Some(v("0.2.0"));
        assert_eq!(step(true, true, &m), Step::Wait);
    }

    #[test]
    fn a_failed_download_is_told_instead() {
        let found = v("0.2.0");
        let now = Situation {
            auto: true,
            idle: true,
            failed: Some(&found),
        };
        assert_eq!(next_step(&found, &Memory::default(), &now), Step::Notify);
    }

    #[test]
    fn a_skipped_version_is_not_offered_but_the_next_one_is() {
        let m = Memory {
            skipped: Some(v("0.2.0")),
            ..Memory::default()
        };
        assert_eq!(offered(Some(v("0.2.0")), &m), None);
        assert_eq!(offered(Some(v("0.2.1")), &m), Some(v("0.2.1")));
        assert_eq!(
            offered(Some(v("0.2.0")), &Memory::default()),
            Some(v("0.2.0"))
        );
        assert_eq!(offered(None, &m), None);
    }

    #[test]
    fn an_installed_update_is_greeted_once() {
        let mut m = Memory {
            attempted: Some(v("0.2.0")),
            ..Memory::default()
        };
        assert!(!just_updated(&m, &v("0.1.0")), "the install did not happen");
        assert!(just_updated(&m, &v("0.2.0")));
        m.greeted = Some(v("0.2.0"));
        assert!(!just_updated(&m, &v("0.2.0")));
    }

    #[test]
    fn checking_by_hand_brings_a_skipped_version_back() {
        let mut m = Memory {
            skipped: Some(v("0.2.0")),
            ..Memory::default()
        };
        assert!(
            !unskip(&mut m, &v("0.1.9")),
            "another version keeps the skip"
        );
        assert_eq!(m.skipped, Some(v("0.2.0")));
        assert!(unskip(&mut m, &v("0.2.0")));
        assert_eq!(m.skipped, None);
    }

    #[test]
    fn memory_round_trips_and_survives_damage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("update.json");
        assert_eq!(Memory::load(&path), Memory::default());
        let m = Memory {
            notified: Some(v("0.2.0-beta.1")),
            attempted: None,
            skipped: Some(v("0.1.9")),
            greeted: None,
        };
        m.save(&path).unwrap();
        assert_eq!(Memory::load(&path), m);
        std::fs::write(&path, b"{oops").unwrap();
        assert_eq!(Memory::load(&path), Memory::default());
    }
}
