//! The turbo version a repository pins, against the one this build links.

mod pin_source;
mod pinned_version;
mod version_error;
mod wanted_version;

pub use pin_source::PinSource;
pub use pinned_version::PinnedVersion;
pub use version_error::VersionError;

/// The turbo version this build links, stamped by build.rs.
pub const LINKED_VERSION: &str = env!("TURBOSHARD_TURBO_VERSION");

/// The same version as a parsed one, checked when the build stamped it.
pub const LINKED_TURBO: semver::Version =
    include!(concat!(env!("OUT_DIR"), "/linked_version.rs"));

#[cfg(test)]
mod tests;
