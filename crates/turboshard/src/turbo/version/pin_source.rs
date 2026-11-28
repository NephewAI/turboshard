//! Where the repository's turbo version came from.

use std::fmt;

use super::LockfileName;

/// Where the repository's turbo version came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinSource {
    /// `devDependencies.turbo` in the root package.json.
    DevDependencies,
    /// `dependencies.turbo` in the root package.json.
    Dependencies,
    /// The version a lockfile resolved a range to.
    Lockfile(LockfileName),
}

impl fmt::Display for PinSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DevDependencies => {
                f.write_str("package.json devDependencies.turbo")
            }
            Self::Dependencies => {
                f.write_str("package.json dependencies.turbo")
            }
            Self::Lockfile(name) => write!(f, "resolved in {name}"),
        }
    }
}
