//! Byte offsets of every key and value in the file, from one pass.

use std::collections::BTreeMap;

use saphyr_parser::{Parser, ScanError};

use super::error::ConfigError;
use super::source::{SourceOffset, SourceText};

mod builder;
mod frame;
mod path;

use builder::SpanBuilder;
pub use path::{ItemIndex, KeyPath};

/// Where a key and its value start in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySpan {
    /// Where the key starts; a list item has none, so this is its value.
    pub key: SourceOffset,
    /// Where the value starts.
    pub value: SourceOffset,
}

/// Every key path in the file and where it sits.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpanIndex {
    /// Spans by path; looked up, and walked in path order.
    spans: BTreeMap<KeyPath, KeySpan>,
}

impl SpanIndex {
    /// Indexes the file's keys and values.
    pub fn from_yaml(
        path: &str,
        text: &SourceText,
    ) -> Result<Self, ConfigError> {
        let mut builder = SpanBuilder::new(text);
        let mut parser = Parser::new_from_str(text.as_ref());
        parser
            .load(&mut builder, false)
            .map_err(|error| ConfigError::from_scan_error(path, &error))?;
        Ok(Self {
            spans: builder.spans,
        })
    }

    /// Where a path sits, if the file has it.
    #[must_use]
    pub fn find_span(&self, path: &KeyPath) -> Option<&KeySpan> {
        self.spans.get(path)
    }

    /// Every path in the file, in order.
    pub fn span_paths(&self) -> impl Iterator<Item = (&KeyPath, &KeySpan)> {
        self.spans.iter()
    }
}

impl ConfigError {
    /// A YAML scan error, as the file's error.
    pub(super) fn from_scan_error(path: &str, error: &ScanError) -> Self {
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
