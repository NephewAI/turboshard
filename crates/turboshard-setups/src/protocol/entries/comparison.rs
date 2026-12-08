//! This module holds how the names of a file command's entries compare.

use bolero_generator::TypeGenerator;

use crate::protocol::entry_name::EntryName;

/// # Entry Name Comparison
///
/// How the names of a file command's entries compare, which decides which
/// earlier entry a repeated name overwrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NameComparison {
    /// Names compare byte for byte, as `GITHUB_ENV` does on Linux.
    Exact,
    /// Names compare ignoring case, as `GITHUB_OUTPUT` and `GITHUB_STATE` do.
    IgnoreCase,
}

impl NameComparison {
    /// Returns the name in the form that the runner's dictionary compares it.
    pub(super) fn fold_name(self, name: &EntryName) -> EntryName {
        match self {
            Self::Exact => name.clone(),
            Self::IgnoreCase => name.uppercase_per_character(),
        }
    }
}

#[cfg(test)]
mod comparison_tests;
