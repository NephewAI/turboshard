//! The versions in the first line of every log.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;

text_type!(
    /// The turbo version this build links.
    TurboVersion
);

text_type!(
    /// The turboshard version of this build.
    TurboshardVersion
);

/// How the plan's hashes are computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Hasher {
    /// The fork's shared walk.
    SharedWalk,
    /// Turbo's own walk.
    Stock,
}

/// The versions in the first line of every log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    /// turboshard's version.
    pub turboshard: TurboshardVersion,
    /// The turbo this build links, from `build.rs`.
    pub turbo: TurboVersion,
    /// How hashes are computed.
    pub hasher: Hasher,
}

impl Display for Hasher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SharedWalk => "shared-walk",
            Self::Stock => "stock-walk",
        })
    }
}

impl Versions {
    /// The versions compiled into this binary.
    #[must_use]
    pub fn current() -> Self {
        Self {
            turboshard: TurboshardVersion::from(env!("CARGO_PKG_VERSION")),
            turbo: TurboVersion::from(env!("TURBOSHARD_TURBO_VERSION")),
            hasher: Hasher::SharedWalk,
        }
    }
}

impl Display for Versions {
    /// Prints as `turboshard 1.0.0 (turbo 2.11.13, shared-walk)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "turboshard {} (turbo {}, {})",
            self.turboshard, self.turbo, self.hasher
        )
    }
}

#[cfg(test)]
mod tests;
