//! The version guard: the repository's turbo must be the one this links.

mod error;
mod guard;
mod pin_source;
mod pinned;
mod wanted;

pub use error::VersionError;
pub use guard::Version;
pub use pin_source::PinSource;
pub use pinned::Pinned;

/// The turbo version this build links, stamped by build.rs.
pub(crate) const LINKED: &str = env!("TURBOSHARD_TURBO_VERSION");

#[cfg(test)]
mod tests;
