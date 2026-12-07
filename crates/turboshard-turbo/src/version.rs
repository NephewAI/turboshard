//! The turbo version a repository pins, against the one this build links.

mod pinned;
mod source;
mod wanted;

pub use pinned::PinnedVersion;
pub use source::PinSource;

/// The turbo version this build links, stamped by build.rs.
pub const LINKED_VERSION: &str = env!("TURBOSHARD_TURBO_VERSION");

#[cfg(test)]
mod tests;
