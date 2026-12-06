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

/// The same version, parsed; build.rs only stamps digits.
pub const LINKED_TURBO: semver::Version = semver::Version::new(
    read_stamped(env!("TURBOSHARD_TURBO_MAJOR")),
    read_stamped(env!("TURBOSHARD_TURBO_MINOR")),
    read_stamped(env!("TURBOSHARD_TURBO_PATCH")),
);

/// A number stamped by build.rs.
const fn read_stamped(digits: &str) -> u64 {
    match u64::from_str_radix(digits, 10) {
        Ok(number) => number,
        Err(_) => 0,
    }
}

#[cfg(test)]
mod tests;
