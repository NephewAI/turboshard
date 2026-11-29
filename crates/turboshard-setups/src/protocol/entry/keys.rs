//! How a file command's names compare.

use bolero_generator::TypeGenerator;

use crate::protocol::text::EntryName;

/// How a file command's names compare, which decides what a repeat overwrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum EntryKeys {
    /// Byte for byte, as `GITHUB_ENV` does on Linux.
    Exact,
    /// Ignoring case, as `GITHUB_OUTPUT` and `GITHUB_STATE` do.
    IgnoreCase,
}

impl EntryKeys {
    /// The name as the runner's dictionary compares it.
    pub(super) fn fold_name(self, name: &EntryName) -> EntryName {
        match self {
            Self::Exact => name.clone(),
            Self::IgnoreCase => name.upper_cased(),
        }
    }
}

#[cfg(test)]
mod tests;
