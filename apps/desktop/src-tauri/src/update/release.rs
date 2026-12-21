use semver::Version;
use serde::Deserialize;

const REPO: &str = "https://github.com/MykhailoBovtriuk/rc4";

/// The fields rc4 needs from an item of GitHub's release list.
#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    body: Option<String>,
}

/// The newest release above `current`. Without `beta`, pre-releases do not exist.
pub fn newer(releases: &[Release], current: &Version, beta: bool) -> Option<Version> {
    releases
        .iter()
        .filter(|r| !r.draft)
        .filter_map(|r| {
            let version: Version = r.tag_name.strip_prefix('v')?.parse().ok()?;
            let trial = r.prerelease || !version.pre.is_empty();
            (beta || !trial).then_some(version)
        })
        .filter(|v| v > current)
        .max()
}

/// The points («* …» or «- …» lines) of every release after `current` up to `found`, newest
/// first, without GitHub's «by @someone in <link>» tails. Betas count only on the way to a beta.
pub fn notes(releases: &[Release], current: &Version, found: &Version) -> Vec<String> {
    let mut picked: Vec<(Version, &str)> = releases
        .iter()
        .filter(|r| !r.draft)
        .filter_map(|r| {
            let version: Version = r.tag_name.strip_prefix('v')?.parse().ok()?;
            let trial = r.prerelease || !version.pre.is_empty();
            let wanted =
                version > *current && version <= *found && (!trial || !found.pre.is_empty());
            wanted.then_some((version, r.body.as_deref().unwrap_or_default()))
        })
        .collect();
    picked.sort_by(|a, b| b.0.cmp(&a.0));
    picked
        .into_iter()
        .flat_map(|(_, body)| points(body))
        .collect()
}

fn points(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|line| {
            let line = line.trim();
            let text = line
                .strip_prefix("* ")
                .or_else(|| line.strip_prefix("- "))?;
            let text = text.split(" by @").next().unwrap_or(text).trim();
            (!text.is_empty()).then(|| text.to_string())
        })
        .collect()
}

/// Built from the parsed version, so nothing from the network decides which page opens.
pub fn page(version: &Version) -> String {
    format!("{REPO}/releases/tag/v{version}")
}

pub fn manifest(version: &Version) -> String {
    format!("{REPO}/releases/download/v{version}/latest.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(json: &str, current: &str, beta: bool) -> Option<String> {
        let releases: Vec<Release> = serde_json::from_str(json).unwrap();
        newer(&releases, &current.parse().unwrap(), beta).map(|v| v.to_string())
    }

    const LIST: &str = r#"[
        {"tag_name":"v0.3.0","draft":true,"prerelease":false},
        {"tag_name":"v0.2.0-beta.2","draft":false,"prerelease":true},
        {"tag_name":"v0.2.0-beta.10","draft":false,"prerelease":true},
        {"tag_name":"v0.1.1","draft":false,"prerelease":false},
        {"tag_name":"v0.1.2","draft":false,"prerelease":false},
        {"tag_name":"nightly","draft":false,"prerelease":false}
    ]"#;

    #[test]
    fn stable_channel_takes_the_highest_full_release() {
        assert_eq!(pick(LIST, "0.1.0", false).as_deref(), Some("0.1.2"));
    }

    #[test]
    fn beta_channel_sees_pre_releases_too() {
        assert_eq!(pick(LIST, "0.1.2", true).as_deref(), Some("0.2.0-beta.10"));
    }

    #[test]
    fn a_full_release_replaces_its_betas_on_both_channels() {
        let list = r#"[{"tag_name":"v0.2.0"},{"tag_name":"v0.2.0-beta.1","prerelease":true}]"#;
        assert_eq!(pick(list, "0.2.0-beta.1", false).as_deref(), Some("0.2.0"));
        assert_eq!(pick(list, "0.2.0-beta.1", true).as_deref(), Some("0.2.0"));
    }

    #[test]
    fn either_the_flag_or_the_tag_marks_a_pre_release() {
        let list = r#"[{"tag_name":"v0.2.0","prerelease":true},{"tag_name":"v0.3.0-beta.1"}]"#;
        assert_eq!(pick(list, "0.1.0", false), None);
    }

    #[test]
    fn nothing_when_current_or_list_is_empty() {
        assert_eq!(pick(LIST, "0.1.2", false), None);
        assert_eq!(pick("[]", "0.1.2", true), None);
    }

    #[test]
    fn notes_gather_the_points_of_every_skipped_release_newest_first() {
        let list = r###"[
            {"tag_name":"v0.0.5","body":"## What's Changed\n* Update card by @me in https://x/pull/3\n\n**Full Changelog**: https://x"},
            {"tag_name":"v0.0.4","body":"- Version in settings\r\n- Brightness slider by @me in https://x/pull/2"},
            {"tag_name":"v0.0.3","body":"* Already installed"},
            {"tag_name":"v0.0.6-beta.1","prerelease":true,"body":"* Beta only"}
        ]"###;
        let releases: Vec<Release> = serde_json::from_str(list).unwrap();
        let notes = notes(
            &releases,
            &"0.0.3".parse().unwrap(),
            &"0.0.5".parse().unwrap(),
        );
        assert_eq!(
            notes,
            vec!["Update card", "Version in settings", "Brightness slider"]
        );
    }

    #[test]
    fn a_release_without_points_adds_nothing() {
        let list = r#"[{"tag_name":"v0.0.4"},{"tag_name":"v0.0.5","body":"Just text"}]"#;
        let releases: Vec<Release> = serde_json::from_str(list).unwrap();
        let notes = notes(
            &releases,
            &"0.0.3".parse().unwrap(),
            &"0.0.5".parse().unwrap(),
        );
        assert_eq!(notes, Vec::<String>::new());
    }

    #[test]
    fn links_point_at_the_exact_release() {
        let v = "0.2.0-beta.1".parse().unwrap();
        assert!(page(&v).ends_with("/rc4/releases/tag/v0.2.0-beta.1"));
        assert!(manifest(&v).ends_with("/rc4/releases/download/v0.2.0-beta.1/latest.json"));
    }
}
