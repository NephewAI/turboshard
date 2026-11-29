//! One table cell.

use std::fmt::{self, Display};

/// One table cell, kept on a line with its markup escaped.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TableCell(String);

impl TableCell {
    /// Plain text with markup escaped; line breaks become spaces.
    #[must_use]
    pub(crate) fn from_text(text: &str) -> Self {
        let mut out = String::with_capacity(text.len());
        for each in text.chars() {
            match each {
                '|' => out.push_str("\\|"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '&' => out.push_str("&amp;"),
                '`' => out.push('\''),
                '\r' | '\n' => out.push(' '),
                other => out.push(other),
            }
        }
        Self(out)
    }

    /// Text as a code span, such as a task id.
    #[must_use]
    pub(crate) fn from_code(text: &str) -> Self {
        Self(format!("`{}`", Self::from_text(text).0))
    }
}

impl Display for TableCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
