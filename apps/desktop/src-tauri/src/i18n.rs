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
static NL: LazyLock<Locale> =
    LazyLock::new(|| Locale::parse("nl", include_str!("../../locales/nl.json")));

pub fn for_tag(tag: &str) -> &'static Locale {
    match tag {
        "uk" => &UK,
        "nl" => &NL,
        _ => &EN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_table_by_tag_and_english_otherwise() {
        assert_eq!(for_tag("uk").lang, "uk");
        assert_eq!(for_tag("nl").lang, "nl");
        assert_eq!(for_tag("en").lang, "en");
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
