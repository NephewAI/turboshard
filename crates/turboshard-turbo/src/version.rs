//! The version guard: the repository's turbo must be the one this links.

mod error;
mod guard;
mod pin_source;
mod pinned;
mod turbo_version;
mod wanted;

pub use error::VersionError;
pub use guard::VersionGuard;
pub use pin_source::PinSource;
pub use pinned::PinnedVersion;
pub use turbo_version::TurboVersion;

/// The turbo version this build links, stamped by build.rs.
pub const LINKED: &str = env!("TURBOSHARD_TURBO_VERSION");

#[cfg(test)]
mod tests;
