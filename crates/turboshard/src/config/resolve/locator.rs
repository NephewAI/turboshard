//! Where things are in the file, for errors.

use crate::actions::protocol::SourcePath;
use crate::actions::protocol::SourcePlace;
use crate::config::source::{Offset, SourceText};
use crate::config::span::{KeyPath, SpanIndex};

/// Where things are in the file, for errors.
#[derive(Debug, Clone, Copy)]
pub struct Locator<'a> {
    /// The file's name.
    pub file: &'a SourcePath,
    /// Its text.
    pub text: &'a SourceText,
    /// Its keys and values.
    pub spans: &'a SpanIndex,
}

/// Which end of an entry an error points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::config) enum Side {
    /// The key.
    Key,
    /// The value.
    Value,
}

impl Locator<'_> {
    /// Where a path is, or its nearest ancestor that is.
    pub(in crate::config) fn place(
        &self,
        path: &KeyPath,
        side: Side,
    ) -> SourcePlace {
        let mut path = path.clone();
        loop {
            if let Some(span) = self.spans.get(&path) {
                let at = match side {
                    Side::Key => span.key,
                    Side::Value => span.value,
                };
                return self.text.location(self.file, at);
            }
            let Some(parent) = path.parent() else {
                let start = Offset(0);
                return self.text.location(self.file, start);
            };
            path = parent;
        }
    }
}
