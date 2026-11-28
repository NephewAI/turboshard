//! Byte ranges for every key and value in the file, from one pass.

use std::collections::BTreeMap;

use saphyr_parser::{Parser, ScanError};

use super::error::ConfigError;
use super::source::{ByteSpan, SourceText};
use crate::actions::protocol::SourcePath;

mod builder;
mod frame;
mod path;

use builder::Builder;
pub use path::{ItemIndex, KeyPath, Segment};

/// Where a key and its value sit in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// The key's text; a list item has none, so this is its value.
    pub key: ByteSpan,
    /// The value's text, a whole mapping or list included.
    pub value: ByteSpan,
}

impl Span {
    /// Stretches the value over a finished container; an item's key follows.
    pub(super) fn stretch(&mut self, whole: ByteSpan) {
        let item = self.key == self.value;
        self.value = whole;
        if item {
            self.key = whole;
        }
    }
}

/// Every key path in the file and where it sits.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpanIndex {
    /// Spans by path; looked up, and walked in path order.
    spans: BTreeMap<KeyPath, Span>,
}

impl SpanIndex {
    /// Indexes the file's keys and values.
    pub fn from_yaml(
        path: &SourcePath,
        text: &SourceText,
    ) -> Result<Self, ConfigError> {
        let mut builder = Builder::new(text);
        let mut parser = Parser::new_from_str(text.as_ref());
        parser
            .load(&mut builder, false)
            .map_err(|error| ConfigError::scan(path, &error))?;
        Ok(Self {
            spans: builder.spans,
        })
    }

    /// Where a path sits, if the file has it.
    #[must_use]
    pub fn get(&self, path: &KeyPath) -> Option<&Span> {
        self.spans.get(path)
    }

    /// Every path in the file, in order.
    pub fn paths(&self) -> impl Iterator<Item = (&KeyPath, &Span)> {
        self.spans.iter()
    }
}

impl ConfigError {
    /// A YAML scan error, as the file's error.
    pub(super) fn scan(path: &SourcePath, error: &ScanError) -> Self {
        Self::at_marker(
            path,
            error.marker().line(),
            error.marker().col(),
            error.info(),
        )
    }
}

#[cfg(test)]
mod tests;
