use std::collections::HashMap;
use std::sync::LazyLock;

pub struct Locale {
    pub lang: &'static str,
    table: HashMap<String, String>,
}

impl Locale {
    pub fn parse(lang: &'static str, json: &str) -> Self {
        Self {
            lang,
            table: serde_json::from_str(json).expect("locale files are valid JSON objects"),
        }
    }

    pub fn t(&self, key: &str) -> String {
        self.table
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    pub fn with(&self, key: &str, name: &str, value: &str) -> String {
        self.t(key).replace(&format!("{{{name}}}"), value)
    }
}

static EN: LazyLock<Locale> =
    LazyLock::new(|| Locale::parse("en", include_str!("../../locales/en.json")));
static UK: LazyLock<Locale> =
    LazyLock::new(|| Locale::parse("uk", include_str!("../../locales/uk.json")));

pub fn for_tag(tag: &str) -> &'static Locale {
    if tag.to_ascii_lowercase().starts_with("uk") {
        &UK
    } else {
        &EN
    }
}

/// Ukrainian when it is anywhere in the preferred languages, as the phone remote does.
pub fn system() -> &'static Locale {
    let uk = sys_locale::get_locales().any(|tag| for_tag(&tag).lang == "uk");
    for_tag(if uk { "uk" } else { "en" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_ukrainian_for_uk_tags_only() {
        assert_eq!(for_tag("uk-UA").lang, "uk");
        assert_eq!(for_tag("en-US").lang, "en");
        assert_eq!(for_tag("").lang, "en");
    }

    #[test]
    fn fills_placeholders() {
        assert_eq!(
            for_tag("uk").with("menuConnected", "name", "iPhone"),
            "Підключено: iPhone"
        );
    }
}
