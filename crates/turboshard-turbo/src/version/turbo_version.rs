//! A turbo version, as text.

use std::fmt::{self, Display};

/// A turbo version: `2.11.13`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    ::bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct TurboVersion(pub String);

impl From<&str> for TurboVersion {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl From<String> for TurboVersion {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl std::borrow::Borrow<str> for TurboVersion {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl Display for TurboVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
