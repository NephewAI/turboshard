//! The program versions that the first line of every log prints.

use std::fmt::{self, Display};

use turboshard_turbo::LINKED_VERSION;

/// # Program Versions
///
/// The turboshard and turbo versions that the binary was built with, printed as
/// the first line of every log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramVersions {
    /// The turboshard crate version from `Cargo.toml`.
    pub turboshard: String,
    /// The version of the turbo crates that this build links, which `build.rs`
    /// records.
    pub turbo: String,
}

impl ProgramVersions {
    /// # Versions Of This Binary
    ///
    /// Reads the turboshard and turbo versions that were compiled into the
    /// running binary.
    #[must_use]
    pub fn from_binary() -> Self {
        Self {
            turboshard: String::from(env!("CARGO_PKG_VERSION")),
            turbo: String::from(LINKED_VERSION),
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
mod program_versions_tests;
