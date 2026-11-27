//! How a file command's names compare.

use bolero_generator::TypeGenerator;

use crate::actions::protocol::text::EntryName;

/// How a file command's names compare, which decides what a repeat overwrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Keys {
    /// Byte for byte, as `GITHUB_ENV` does on Linux.
    Exact,
    /// Ignoring case, as `GITHUB_OUTPUT` and `GITHUB_STATE` do.
    IgnoreCase,
}

impl Keys {
    /// The name as the runner's dictionary compares it.
    pub(super) fn fold(self, name: &EntryName) -> EntryName {
        match self {
            Self::Exact => name.clone(),
            Self::IgnoreCase => EntryName::from(
                name.as_ref().chars().map(Self::upper).collect::<String>(),
            ),
        }
    }

    /// A character upper-cased one-for-one, as .NET's ordinal ignore-case does.
    fn upper(character: char) -> char {
        let mut upper = character.to_uppercase();
        match (upper.next(), upper.next()) {
            (Some(single), None) => single,
            _ => character,
        }
    }
}

#[cfg(test)]
mod tests;
