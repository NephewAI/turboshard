//! The table cell type that keeps its text on one line with markup escaped.

use std::fmt::{self, Display};

/// # Markdown Table Cell
///
/// The text of one table cell, kept on a single line with its Markdown and HTML
/// markup escaped.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TableCell(String);

impl From<&str> for TableCell {
    /// Escapes the markup in plain text and turns line breaks into spaces.
    fn from(text: &str) -> Self {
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
}

impl TableCell {
    /// Makes a cell that shows the text as a code span, such as a task id.
    #[must_use]
    pub(crate) fn from_code(text: &str) -> Self {
        Self(format!("`{}`", Self::from(text).0))
    }
}

impl Display for TableCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
