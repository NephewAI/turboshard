//! The version guard: the repository's turbo must be the one this links.

use std::fmt;

mod error;
mod guard;
mod pin_source;
mod pinned;
mod wanted;

pub use error::VersionError;
pub use guard::Version;
pub use pin_source::PinSource;
pub use pinned::Pinned;

use crate::logging::TurboVersion;

/// The turbo version this build links, stamped by build.rs.
pub(crate) const LINKED: &str = env!("TURBOSHARD_TURBO_VERSION");

text_type!(
    /// The lockfile's file name, such as `pnpm-lock.yaml`.
    LockfileName
);

text_type!(
    /// What the filesystem, the lockfile or turbo said.
    Detail
);

text_type!(
    /// A line of advice for the person who reads the error.
    Advice
);

impl Detail {
    /// The text of `error`.
    fn of(error: &impl fmt::Display) -> Self {
        Self::from(error.to_string())
    }
}

impl TurboVersion {
    /// The turbo version this build links.
    #[must_use]
    pub fn linked() -> Self {
        Self::from(LINKED)
    }
}

#[cfg(test)]
mod tests;
