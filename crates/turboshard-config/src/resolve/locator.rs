//! Where things are in the file, for errors.

use crate::place::SourcePlace;
use crate::source::{SourceOffset, SourceText};
use crate::span::{KeyPath, SpanIndex};

/// Where things are in the file, for errors.
#[derive(Debug, Clone, Copy)]
pub struct SourceLocator<'a> {
    /// The file's name.
    pub file: &'a String,
    /// Its text.
    pub text: &'a SourceText,
    /// Its keys and values.
    pub spans: &'a SpanIndex,
}

/// Which end of an entry an error points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlaceSide {
    /// The key.
    Key,
    /// The value.
    Value,
}

impl SourceLocator<'_> {
    /// Where a path is, or its nearest ancestor that is.
    pub(crate) fn place_path(
        &self,
        path: &KeyPath,
        side: PlaceSide,
    ) -> SourcePlace {
        let mut path = path.clone();
        loop {
            if let Some(span) = self.spans.find_span(&path) {
                let at = match side {
                    PlaceSide::Key => span.key,
                    PlaceSide::Value => span.value,
                };
                return self.text.source_place_at(self.file, at);
            }
            let Some(parent) = path.parent_path() else {
                let start = SourceOffset(0);
                return self.text.source_place_at(self.file, start);
            };
            path = parent;
        }
    }
}
