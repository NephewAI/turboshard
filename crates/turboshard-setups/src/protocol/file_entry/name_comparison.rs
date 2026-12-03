//! How a file command's names compare.

use bolero_generator::TypeGenerator;

use crate::protocol::entry_name::EntryName;

/// How a file command's names compare, which decides what a repeat overwrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NameComparison {
    /// Byte for byte, as `GITHUB_ENV` does on Linux.
    Exact,
    /// Ignoring case, as `GITHUB_OUTPUT` and `GITHUB_STATE` do.
    IgnoreCase,
}

impl NameComparison {
    /// The name as the runner's dictionary compares it.
    pub(super) fn fold_name(self, name: &EntryName) -> EntryName {
        match self {
            Self::Exact => name.clone(),
            Self::IgnoreCase => name.uppercase_per_character(),
        }
    }
}

#[cfg(test)]
mod tests;
