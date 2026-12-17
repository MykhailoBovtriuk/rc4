use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The language chosen on the computer; the phone shows the same one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Uk,
    Nl,
    /// Also any tag this version does not know, so that it never costs the rest of the settings.
    #[default]
    #[serde(other)]
    En,
}

impl Language {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Uk => "uk",
            Self::Nl => "nl",
            Self::En => "en",
        }
    }
}
