//! The turbo version a repository pins and the one this build links, and the
//! check that they match.

mod pinned;
mod source;
mod wanted;

pub use pinned::PinnedVersion;
pub use source::PinSource;

/// The turbo version this build links, stamped into the build by `build.rs`.
pub const LINKED_VERSION: &str = env!("TURBOSHARD_TURBO_VERSION");

#[cfg(test)]
mod tests;
