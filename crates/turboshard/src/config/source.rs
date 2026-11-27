//! The file's text and positions in it.

use crate::actions::protocol::{Column, Line, SourcePath};
use crate::exit::Location;

/// The config file's text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceText(pub String);

/// A position in the text, in bytes from its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Offset(pub usize);

/// A range of the text, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteSpan {
    /// Where it starts.
    pub start: Offset,
    /// Where it ends, exclusive.
    pub end: Offset,
}

/// The byte offset of each char in a text.
#[derive(Debug, Clone)]
pub(super) struct Offsets(Vec<usize>);

impl From<String> for SourceText {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl AsRef<str> for SourceText {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl SourceText {
    /// The file, line and column of a position, counted in chars from 1.
    #[must_use]
    pub fn location(&self, file: &SourcePath, at: Offset) -> Location {
        let before = self.0.get(..at.0).unwrap_or_default();
        let lines = before.matches('\n').count();
        let column = before
            .rsplit('\n')
            .next()
            .map_or(0, |last| last.chars().count());
        Location {
            file: file.clone(),
            line: Line(Self::from_one(lines)),
            column: Column(Self::from_one(column)),
        }
    }

    /// A count as a position from 1.
    fn from_one(count: usize) -> u32 {
        u32::try_from(count).unwrap_or(u32::MAX).saturating_add(1)
    }
}

impl Offsets {
    /// The offsets of a text's chars.
    pub(super) fn new(text: &SourceText) -> Self {
        let mut at: Vec<usize> =
            text.0.char_indices().map(|(byte, _)| byte).collect();
        at.push(text.0.len());
        Self(at)
    }

    /// The bytes between two char positions.
    pub(super) fn span(&self, start: usize, end: usize) -> ByteSpan {
        let byte = |index: usize| {
            self.0.get(index).or(self.0.last()).copied().unwrap_or(0)
        };
        ByteSpan {
            start: Offset(byte(start)),
            end: Offset(byte(end)),
        }
    }
}
