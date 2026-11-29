//! The versions in the first line of every log.

use std::fmt::{self, Display};

text_type!(
    /// The turbo version this build links.
    TurboVersion
);

text_type!(
    /// The turboshard version of this build.
    TurboshardVersion
);

/// The versions in the first line of every log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    /// turboshard's version.
    pub turboshard: TurboshardVersion,
    /// The turbo this build links, from `build.rs`.
    pub turbo: TurboVersion,
}

impl Versions {
    /// The versions compiled into this binary.
    #[must_use]
    pub fn current() -> Self {
        Self {
            turboshard: TurboshardVersion::from(env!("CARGO_PKG_VERSION")),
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
