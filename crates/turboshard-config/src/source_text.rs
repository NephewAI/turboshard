//! The file's text and positions in it.

use crate::source_place::{SourceColumn, SourceLine, SourcePlace};

/// The config file's text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceText(pub String);

/// A position in the text, in bytes from its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceOffset(pub usize);

/// The byte offset of each char in a text, and of its end.
#[derive(Debug, Clone)]
pub(super) struct CharOffsets(Vec<usize>);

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
    /// The file, line and column of an offset, counted in chars from 1.
    #[must_use]
    pub fn locate_offset(&self, file: &str, at: SourceOffset) -> SourcePlace {
        let before = self.0.get(..at.0).unwrap_or_default();
        let lines = before.matches('\n').count();
        let column = before
            .rsplit('\n')
            .next()
            .map_or(0, |last| last.chars().count());
        SourcePlace {
            file: file.to_owned(),
            line: SourceLine::from_zero_based(lines),
            column: SourceColumn::from_zero_based(column),
        }
    }
}

impl From<&SourceText> for CharOffsets {
    fn from(text: &SourceText) -> Self {
        let starts = text.0.char_indices().map(|(byte, _)| byte);
        Self(starts.chain([text.0.len()]).collect())
    }
}

impl CharOffsets {
    /// The byte offset of a char position, or of the end past it.
    pub(super) fn find_offset(&self, index: usize) -> SourceOffset {
        let byte = self.0.get(index).or(self.0.last()).copied();
        SourceOffset(byte.unwrap_or(0))
    }
}
