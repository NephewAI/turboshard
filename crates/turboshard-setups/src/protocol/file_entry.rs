//! The entries of a file command's file.

mod entry_file;
mod entry_reader;
mod name_comparison;

use bolero_generator::TypeGenerator;

pub use self::entry_file::EntryFile;
pub use self::name_comparison::NameComparison;
use super::entry_name::EntryName;
use uuid::Uuid;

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
mod tests;
