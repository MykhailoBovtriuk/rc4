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
    fn links_point_at_the_exact_release() {
        let v = "0.2.0-beta.1".parse().unwrap();
        assert!(page(&v).ends_with("/rc4/releases/tag/v0.2.0-beta.1"));
        assert!(manifest(&v).ends_with("/rc4/releases/download/v0.2.0-beta.1/latest.json"));
    }
}
