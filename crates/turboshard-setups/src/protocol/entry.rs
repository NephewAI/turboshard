//! The entries of a file command's file.

mod file;
mod keys;
mod reader;

use bolero_generator::TypeGenerator;

pub use self::file::EntryFile;
pub use self::keys::EntryKeys;
use super::delimiter::{DelimiterSeed, HeredocDelimiter};
use super::text::EntryName;

/// One name and value of a file command's file.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct FileEntry {
    /// The key.
    pub name: EntryName,
    /// The value, which may span lines.
    pub value: String,
}

impl FileEntry {
    /// A name and value as a heredoc, without copying them into an entry.
    pub(super) fn render_heredoc(
        name: &str,
        value: &str,
        first: DelimiterSeed,
    ) -> String {
        let delimiter = HeredocDelimiter::choose_avoiding(value, first);
        format!("{name}<<{delimiter}\n{value}\n{delimiter}\n")
    }
}

#[cfg(test)]
mod tests;
