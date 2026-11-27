//! The line that ends a heredoc.

use std::fmt::{self, Display, Write as _};
use std::hash::{BuildHasher, Hasher, RandomState};

use bolero_generator::TypeGenerator;

/// A number from the system's random state, to build a delimiter from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) struct Seed(u64);

/// The line that ends a heredoc, which the value never holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Delimiter(String);

impl Seed {
    /// A fresh number from std's random state, different each call.
    pub(super) fn random() -> Self {
        Self(RandomState::new().build_hasher().finish())
    }
}

impl Delimiter {
    /// The delimiter for `first`, grown until the value cannot hold it.
    pub(super) fn avoiding(value: &str, first: Seed) -> Self {
        let mut delimiter = format!("turboshard_{:016x}", first.0);
        while value.contains(delimiter.as_str()) {
            write!(delimiter, "{:x}", Seed::random().0).ok();
        }
        Self(delimiter)
    }
}

impl Display for Delimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests;
