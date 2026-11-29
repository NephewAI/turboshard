//! A file command's file read entry by entry.

use super::FileEntry;
use crate::protocol::error::ProtocolError;
use crate::protocol::text::EntryName;
use turboshard_config::SourceLine;

/// Reads a file command's file entry by entry, the way the runner does.
pub(super) struct EntryReader<'a> {
    /// The lines with their numbers from 1.
    lines: std::iter::Enumerate<std::str::Split<'a, char>>,
}

impl<'a> EntryReader<'a> {
    /// A reader over a file's text, whose last line break ends the last line.
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            lines: text.split('\n').enumerate(),
        }
    }

    /// The line number, from 1, as a `SourceLine`.
    fn to_line(index: usize) -> SourceLine {
        SourceLine(u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1))
    }

    /// The entry of a `name=value` line.
    fn parse_pair(
        index: usize,
        line: &str,
    ) -> Result<FileEntry, ProtocolError> {
        let bad = || ProtocolError::BadEntry {
            line: Self::to_line(index),
            text: String::from(line),
        };
        let (name, value) = line.split_once('=').ok_or_else(bad)?;
        Ok(FileEntry {
            name: name.parse().map_err(|_| bad())?,
            value: String::from(value),
        })
    }

    /// The entry of a `name<<DELIMITER` line and the lines up to the delimiter.
    fn parse_heredoc(
        &mut self,
        index: usize,
        line: &str,
    ) -> Result<FileEntry, ProtocolError> {
        let bad = || ProtocolError::BadEntry {
            line: Self::to_line(index),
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
        Err(ProtocolError::Unterminated { name })
    }
}

impl Iterator for EntryReader<'_> {
    type Item = Result<FileEntry, ProtocolError>;

    fn next(&mut self) -> Option<Self::Item> {
        let (index, line) =
            self.lines.by_ref().find(|(_, line)| !line.is_empty())?;
        let heredoc_first = match (line.find('='), line.find("<<")) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some(equals), Some(heredoc)) => heredoc < equals,
        };
        Some(if heredoc_first {
            self.parse_heredoc(index, line)
        } else {
            Self::parse_pair(index, line)
        })
    }
}

#[cfg(test)]
mod tests;
