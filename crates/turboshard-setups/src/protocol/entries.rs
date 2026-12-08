//! This module holds the entries of a file command's file and how they are read
//! and rendered.

mod comparison;
mod file;
mod reader;

use bolero_generator::TypeGenerator;

pub use self::comparison::NameComparison;
pub use self::file::EntryFile;
use super::entry_name::EntryName;
use uuid::Uuid;

/// # File Entry
///
/// One name and value of a file command's file.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct FileEntry {
    /// The name of the entry, which is its key.
    pub name: EntryName,
    /// The value of the entry, which may span several lines.
    pub value: String,
}

impl FileEntry {
    /// Renders a name and a value as a heredoc without copying them into an
    /// entry.
    pub(super) fn render_heredoc(
        name: &str,
        value: &str,
        first: Uuid,
    ) -> String {
        let mut delimiter = format!("turboshard_{}", first.simple());
        while value.contains(&delimiter) {
            delimiter.push_str(&Uuid::new_v4().simple().to_string());
        }
        format!("{name}<<{delimiter}\n{value}\n{delimiter}\n")
    }
}

#[cfg(test)]
mod entries_tests;
