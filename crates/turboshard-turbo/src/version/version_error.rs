//! Why the repository's turbo version was refused.

use super::pin_source::PinSource;

/// Why the repository's turbo version was refused.
#[derive(Debug, thiserror::Error)]
pub enum VersionError {
    /// The root package.json does not parse.
    #[error("couldn't read the root package.json: {0}")]
    PackageJson(String),
    /// The repository has no turbo dependency.
    #[error(
        "the repository has no turbo dependency: \
         package.json lists none in devDependencies or dependencies"
    )]
    NoTurbo,
    /// The package manager or its lockfile couldn't be read.
    #[error("couldn't resolve turbo from the lockfile: {0}")]
    Lockfile(String),
    /// The lockfile has no entry for the range.
    #[error("the lockfile has no resolution for turbo {range}")]
    Unresolved {
        /// The range package.json asks for.
        range: String,
    },
    /// The repository's turbo is not the linked one.
    #[error(
        "turbo version mismatch: the repository pins turbo {repo} ({pin}), \
         and this build links turbo {linked}"
    )]
    Mismatch {
        /// The repository's version.
        repo: semver::Version,
        /// Where it came from.
        pin: PinSource,
        /// The linked version.
        linked: semver::Version,
    },
}

impl VersionError {
    /// What to do about it, for color-eyre's suggestion.
    #[must_use]
    pub fn suggested_fix(&self) -> Option<String> {
        let Self::Mismatch { repo, linked, .. } = self else {
            return None;
        };
        Some(format!(
            "this action ships turbo {linked} only, and the repository pins \
             {repo}: pin turbo {linked}, or use a turboshard release built \
             for {repo}"
        ))
    }
}
