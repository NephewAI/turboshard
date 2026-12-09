//! This module holds a file command's file after it is read into entries.

use std::collections::BTreeMap;
use std::str::FromStr;

use super::reader::EntryReader;
use super::{FileEntry, NameComparison};
use crate::SetupError;
use crate::protocol::entry_name::EntryName;

/// # File Command Entries
///
/// The entries of a `GITHUB_OUTPUT`, `GITHUB_ENV` or `GITHUB_STATE` file, in
/// the order written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryFile(Vec<FileEntry>);

impl FromStr for EntryFile {
    type Err = SetupError;

    /// # File Command Parser
    ///
    /// Reads `name=value` lines and `name<<DELIMITER` heredocs into entries.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_setups::protocol::{EntryFile, NameComparison};
    ///
    /// let text = "a<b=1\n\r=2\n=3\nc<<EOF\ntwo\nlines\nEOF\n";
    /// let file: EntryFile = text.parse().unwrap();
    /// let latest = file.latest_values(NameComparison::Exact);
    /// let value = |name: &str| latest.get(name).map(String::as_str);
    /// assert_eq!(value("a<b"), Some("1"));
    /// assert_eq!(value("\r"), Some("2"));
    /// assert_eq!(value(""), Some("3"));
    /// assert_eq!(value("c"), Some("two\nlines"));
    /// ```
    fn from_str(text: &str) -> Result<Self, SetupError> {
        EntryReader::new(text).collect::<Result<_, _>>().map(Self)
    }
}

impl EntryFile {
    /// # All File Entries
    ///
    /// Returns every entry, in the order written.
    #[must_use]
    pub fn file_entries(&self) -> &[FileEntry] {
        &self.0
    }

    /// # Latest File Values
    ///
    /// Returns each name's last written value, keyed by the first spelling of
    /// the name that the file used.
    #[must_use]
    pub fn latest_values(
        &self,
        keys: NameComparison,
    ) -> BTreeMap<EntryName, String> {
        let mut spellings: BTreeMap<EntryName, EntryName> = BTreeMap::new();
        let mut latest = BTreeMap::new();
        for entry in &self.0 {
            let first = spellings
                .entry(keys.fold_name(&entry.name))
                .or_insert_with(|| entry.name.clone());
            latest.insert(first.clone(), entry.value.clone());
        }
        latest
    }
}

#[cfg(test)]
mod file_tests;
