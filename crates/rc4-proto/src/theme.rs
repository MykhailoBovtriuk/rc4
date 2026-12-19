use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The theme the computer shows now; the phone shows the same one. «System» is resolved on the
/// computer, so the phone never has to know about it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    /// Also any theme this version does not know.
    #[default]
    #[serde(other)]
    Dark,
}

impl Theme {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}
