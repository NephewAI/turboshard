//! A file command's file, read.

use std::collections::BTreeMap;
use std::str::FromStr;

use super::entry_reader::EntryReader;
use super::{FileEntry, NameComparison};
use crate::protocol::entry_name::EntryName;
use crate::protocol::protocol_error::ProtocolError;

/// The entries of a `GITHUB_OUTPUT`, `GITHUB_ENV` or `GITHUB_STATE` file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryFile(Vec<FileEntry>);

impl FromStr for EntryFile {
    type Err = ProtocolError;

    /// Reads `name=value` lines and `name<<DELIMITER` heredocs.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_setups::protocol::{EntryFile, NameComparison};
    ///
    /// let file: EntryFile = "a=1\nb<<EOF\ntwo\nlines\nEOF\n".parse().unwrap();
    /// let latest = file.latest_values(NameComparison::Exact);
    /// let value = |name: &str| latest.get(name).map(ToString::to_string);
    /// assert_eq!(value("a").as_deref(), Some("1"));
    /// assert_eq!(value("b").as_deref(), Some("two\nlines"));
    /// ```
    fn from_str(text: &str) -> Result<Self, ProtocolError> {
        EntryReader::new(text).collect::<Result<_, _>>().map(Self)
    }
}

impl EntryFile {
    /// Every entry, in the order written.
    #[must_use]
    pub fn file_entries(&self) -> &[FileEntry] {
        &self.0
    }

    /// Each name's value, the last write winning, under its first spelling.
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
mod tests;
