//! The entries of a file command's file.

mod file;
mod keys;
mod reader;

use bolero_generator::TypeGenerator;

pub use self::file::EntryFile;
pub use self::keys::Keys;
use super::delimiter::{Delimiter, Seed};
use super::text::{EntryName, EntryValue};

/// One name and value of a file command's file.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Entry {
    /// The key.
    pub name: EntryName,
    /// The value, which may span lines.
    pub value: EntryValue,
}

impl Entry {
    /// A name and value as a heredoc, without copying them into an entry.
    pub(super) fn heredoc(name: &str, value: &str, first: Seed) -> String {
        let delimiter = Delimiter::avoiding(value, first);
        format!("{name}<<{delimiter}\n{value}\n{delimiter}\n")
    }
}

#[cfg(test)]
mod tests;
