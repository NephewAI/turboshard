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

    /// Builds the error for a line that starts no entry.
    fn refuse_line(index: usize, line: &str) -> SetupError {
        SetupError::BadEntry {
            line: SourceLine::from(index),
            text: String::from(line),
        }
    }

    /// Reads the entry of a `name=value` line, whose name may be empty.
    fn parse_pair(index: usize, line: &str) -> Result<FileEntry, SetupError> {
        line.split_once('=')
            .map(|(name, value)| FileEntry {
                name: EntryName::from(name),
                value: value.to_owned(),
            })
            .ok_or_else(|| Self::refuse_line(index, line))
    }

    /// Reads the entry of a `name<<DELIMITER` line and the lines up to the
    /// delimiter.
    fn parse_heredoc(
        &mut self,
        index: usize,
        line: &str,
    ) -> Result<FileEntry, SetupError> {
        let (name, delimiter) = line
            .split_once("<<")
            .filter(|(name, delimiter)| {
                !name.is_empty() && !delimiter.is_empty()
            })
            .ok_or_else(|| Self::refuse_line(index, line))?;
        let mut body = Vec::new();
        for (_, next) in self.lines.by_ref() {
            if next == delimiter {
                let value = body.join("\n");
                return Ok(FileEntry {
                    name: EntryName::from(name),
                    value,
                });
            }
            body.push(next);
        }
        Err(SetupError::Unterminated {
            name: EntryName::from(name),
        })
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
