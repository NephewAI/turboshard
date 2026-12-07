//! The names of the tracing event fields that become annotation parts, with
//! their parsing.

use std::str::FromStr;

/// The name of a tracing event field that turboshard copies into an annotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldName {
    /// The `message` field, which becomes the annotation text.
    Message,
    /// The `title` field, which becomes the annotation heading.
    Title,
    /// The `file` field, which names the annotated file.
    File,
    /// The `line` field, which gives the first annotated line.
    Line,
    /// The `col` field, which gives the first annotated column.
    Col,
    /// The `end_line` field, which gives the last annotated line.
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
