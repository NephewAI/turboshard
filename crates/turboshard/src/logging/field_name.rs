//! The event fields turboshard reads.

use std::str::FromStr;

/// An event field turboshard reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldName {
    /// `message`.
    Message,
    /// `title`.
    Title,
    /// `file`.
    File,
    /// `line`.
    Line,
    /// `col`.
    Col,
    /// `end_line`.
    EndLine,
}

impl FromStr for FieldName {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        match name {
            "message" => Ok(Self::Message),
            "title" => Ok(Self::Title),
            "file" => Ok(Self::File),
            "line" => Ok(Self::Line),
            "col" => Ok(Self::Col),
            "end_line" => Ok(Self::EndLine),
            _ => Err(()),
        }
    }
}
