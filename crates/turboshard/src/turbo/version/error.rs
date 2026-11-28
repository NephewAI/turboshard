//! Why the guard refused.

use super::pin_source::PinSource;
use super::{Advice, Detail};
use crate::exit::{Classified, Exit};
use crate::logging::TurboVersion;

/// Why the guard refused.
#[derive(Debug, thiserror::Error)]
pub enum VersionError {
    /// The root package.json does not parse.
    #[error("couldn't read the root package.json: {0}")]
    PackageJson(Detail),
    /// The repository has no turbo dependency.
    #[error(
        "the repository has no turbo dependency: \
         package.json lists none in devDependencies or dependencies"
    )]
    NoTurbo,
    /// The package manager or its lockfile couldn't be read.
    #[error("couldn't resolve turbo from the lockfile: {0}")]
    Lockfile(Detail),
    /// The lockfile has no entry for the range.
    #[error("the lockfile has no resolution for turbo {range}")]
    Unresolved {
        /// The range package.json asks for.
        range: TurboVersion,
    },
    /// The repository's turbo is not the linked one.
    #[error(
        "turbo version mismatch: the repository pins turbo {repo} ({pin}), \
         and this build links turbo {linked}"
    )]
    Mismatch {
        /// The repository's version.
        repo: TurboVersion,
        /// Where it came from.
        pin: PinSource,
        /// The linked version.
        linked: TurboVersion,
    },
}

impl Classified for VersionError {
    fn exit(&self) -> Exit {
        Exit::Turbo
    }
}

impl VersionError {
    /// What to do about it, for color-eyre's suggestion.
    #[must_use]
    pub fn suggestion(&self) -> Option<Advice> {
        let Self::Mismatch { repo, .. } = self else {
            return None;
        };
        Some(Advice::from(format!(
            concat!(
                "no release has a {} build yet. Builds follow each turbo ",
                "release within a day; then update the action's pin"
            ),
            repo
        )))
    }
}
