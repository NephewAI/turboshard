//! The turbo version a repository pins, against the one this build links.

mod pin_source;
mod pinned_version;
mod turbo_version;
mod version_error;
mod wanted_version;

pub use pin_source::PinSource;
pub use pinned_version::PinnedVersion;
pub use turbo_version::TurboVersion;
pub use version_error::VersionError;

/// The turbo version this build links, stamped by build.rs.
pub const LINKED_VERSION: &str = env!("TURBOSHARD_TURBO_VERSION");

#[cfg(test)]
mod tests;
