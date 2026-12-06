//! The versions in the first line of every log.

use std::fmt::{self, Display};

use turboshard_turbo::version::{LINKED_VERSION, TurboVersion};

/// The versions in the first line of every log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramVersions {
    /// turboshard's version.
    pub turboshard: String,
    /// The turbo this build links, from `build.rs`.
    pub turbo: TurboVersion,
}

impl ProgramVersions {
    /// The versions compiled into this binary.
    #[must_use]
    pub fn from_binary() -> Self {
        Self {
            turboshard: String::from(env!("CARGO_PKG_VERSION")),
            turbo: TurboVersion::from(LINKED_VERSION),
        }
    }
}

impl Display for ProgramVersions {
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
