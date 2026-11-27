//! A file command's file read entry by entry.

use super::Entry;
use crate::actions::protocol::error::ProtocolError;
use crate::actions::protocol::position::Line;
use crate::actions::protocol::text::{EntryName, EntryValue, Message};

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

    /// The line number, from 1, as a `Line`.
    fn number(index: usize) -> Line {
        Line(u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1))
    }

    /// The entry of a `name=value` line.
    fn pair(index: usize, line: &str) -> Result<Entry, ProtocolError> {
        let bad = || ProtocolError::BadEntry {
            line: Self::number(index),
            text: Message::from(line),
        };
        let (name, value) = line.split_once('=').ok_or_else(bad)?;
        Ok(Entry {
            name: EntryName::from(name),
            value: EntryValue::from(value),
        })
    }

    /// The entry of a `name<<DELIMITER` line and the lines up to the delimiter.
    fn heredoc(
        &mut self,
        index: usize,
        line: &str,
    ) -> Result<Entry, ProtocolError> {
        let bad = || ProtocolError::BadEntry {
            line: Self::number(index),
            text: Message::from(line),
        };
        let (name, delimiter) = line.split_once("<<").ok_or_else(bad)?;
        if name.is_empty() || delimiter.is_empty() {
            return Err(bad());
        }
        let mut body = Vec::new();
        for (_, next) in self.lines.by_ref() {
            if next == delimiter {
                let value = EntryValue::from(body.join("\n"));
                return Ok(Entry {
                    name: EntryName::from(name),
                    value,
                });
            }
            body.push(next);
        }
        Err(ProtocolError::Unterminated {
            name: EntryName::from(name),
        })
    }
}

impl Iterator for EntryReader<'_> {
    type Item = Result<Entry, ProtocolError>;

    fn next(&mut self) -> Option<Self::Item> {
        let (index, line) =
            self.lines.by_ref().find(|(_, line)| !line.is_empty())?;
        let heredoc_first = match (line.find('='), line.find("<<")) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some(equals), Some(heredoc)) => heredoc < equals,
        };
        Some(if heredoc_first {
            self.heredoc(index, line)
        } else {
            Self::pair(index, line)
        })
    }
}

#[cfg(test)]
mod tests;
