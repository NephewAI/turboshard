//! The places a repository's turbo version can be read from.

use std::fmt;

/// # Pin Source
///
/// The place that the repository's turbo version was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinSource {
    /// The `devDependencies.turbo` entry in the root `package.json`.
    DevDependencies,
    /// The `dependencies.turbo` entry in the root `package.json`.
    Dependencies,
    /// The version that the named lockfile resolved a range to.
    Lockfile(String),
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
