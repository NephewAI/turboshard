//! A file command's file, read.

use std::collections::BTreeMap;
use std::str::FromStr;

use super::reader::EntryReader;
use super::{Entry, Keys};
use crate::actions::protocol::error::ProtocolError;
use crate::actions::protocol::text::{EntryName, EntryValue};

/// The entries of a `GITHUB_OUTPUT`, `GITHUB_ENV` or `GITHUB_STATE` file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryFile(Vec<Entry>);

impl FromStr for EntryFile {
    type Err = ProtocolError;

    /// Reads `name=value` lines and `name<<DELIMITER` heredocs.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::protocol::{EntryFile, Keys};
    ///
    /// let file: EntryFile = "a=1\nb<<EOF\ntwo\nlines\nEOF\n".parse().unwrap();
    /// let latest = file.latest(Keys::Exact);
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
    pub fn entries(&self) -> &[Entry] {
        &self.0
    }

    /// Each name's value, the last write winning, under its first spelling.
    #[must_use]
    pub fn latest(&self, keys: Keys) -> BTreeMap<EntryName, EntryValue> {
        let mut spellings: BTreeMap<EntryName, EntryName> = BTreeMap::new();
        let mut latest = BTreeMap::new();
        for entry in &self.0 {
            let first = spellings
                .entry(keys.fold(&entry.name))
                .or_insert_with(|| entry.name.clone());
            latest.insert(first.clone(), entry.value.clone());
        }
        latest
    }
}

#[cfg(test)]
mod tests;
