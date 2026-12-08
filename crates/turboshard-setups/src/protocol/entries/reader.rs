//! This module reads a file command's file entry by entry.

use super::FileEntry;
use crate::SetupError;
use crate::protocol::SourceLine;
use crate::protocol::entry_name::EntryName;

/// Reads a file command's file entry by entry, the way the runner does.
pub(super) struct EntryReader<'a> {
    /// The lines of the file, paired with their zero-based index.
    lines: std::iter::Enumerate<std::str::Split<'a, char>>,
}

impl<'a> EntryReader<'a> {
    /// Creates a reader over the text of a file, where the last line break ends
    /// the last line.
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            lines: text.split('\n').enumerate(),
        }
    }

    /// Returns the one-based line number for a zero-based line index.
    fn number_line(index: usize) -> SourceLine {
        SourceLine::from(index)
    }

    /// Reads the entry of a `name=value` line.
    fn parse_pair(index: usize, line: &str) -> Result<FileEntry, SetupError> {
        let bad = || SetupError::BadEntry {
            line: Self::number_line(index),
            text: String::from(line),
        };
        let (name, value) = line.split_once('=').ok_or_else(bad)?;
        Ok(FileEntry {
            name: name.parse().map_err(|_| bad())?,
            value: String::from(value),
        })
    }

    /// Reads the entry of a `name<<DELIMITER` line and the lines up to the
    /// delimiter.
    fn parse_heredoc(
        &mut self,
        index: usize,
        line: &str,
    ) -> Result<FileEntry, SetupError> {
        let bad = || SetupError::BadEntry {
            line: Self::number_line(index),
            text: String::from(line),
        };
        let (name, delimiter) = line.split_once("<<").ok_or_else(bad)?;
        let name: EntryName = name.parse().map_err(|_| bad())?;
        if delimiter.is_empty() {
            return Err(bad());
        }
        let mut body = Vec::new();
        for (_, next) in self.lines.by_ref() {
            if next == delimiter {
                let value = body.join("\n");
                return Ok(FileEntry { name, value });
            }
            body.push(next);
        }
        Err(SetupError::Unterminated { name })
    }
}

impl Iterator for EntryReader<'_> {
    type Item = Result<FileEntry, SetupError>;

    fn next(&mut self) -> Option<Self::Item> {
        let (index, line) =
            self.lines.by_ref().find(|(_, line)| !line.is_empty())?;
        let heredoc_first =
            (line.split_once('=').map_or(line, |(before, _)| before))
                .contains("<<");
        Some(if heredoc_first {
            self.parse_heredoc(index, line)
        } else {
            Self::parse_pair(index, line)
        })
    }
}

#[cfg(test)]
mod reader_tests;
