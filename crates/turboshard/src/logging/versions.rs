//! The versions in the first line of every log.

use std::fmt::{self, Display};

/// The versions in the first line of every log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    /// turboshard's version.
    pub turboshard: String,
    /// The turbo this build links, from `build.rs`.
    pub turbo: TurboVersion,
}

impl Versions {
    /// The versions compiled into this binary.
    #[must_use]
    pub fn current() -> Self {
        Self {
            turboshard: String::from(env!("CARGO_PKG_VERSION")),
            turbo: TurboVersion::from(env!("TURBOSHARD_TURBO_VERSION")),
        }
    }
}

impl Display for Versions {
    /// Prints as `turboshard 1.0.0 (turbo 2.11.13, shared-walk)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "turboshard {} (turbo {}, shared-walk)",
            self.turboshard, self.turbo
        )
    }
}

#[cfg(test)]
mod tests;

/// The turbo version, as a repository pins it or this build links it.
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
