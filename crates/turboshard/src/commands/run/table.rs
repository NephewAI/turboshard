//! Markdown tables for the step summary.

mod cell;
mod line;

use std::fmt::{self, Display};

pub use self::cell::TableCell;
use self::line::TableLine;

/// A Markdown table: a header, then a row per entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownTable {
    /// The column titles.
    head: Vec<TableCell>,
    /// The rows, each as wide as the head.
    rows: Vec<Vec<TableCell>>,
}

impl MarkdownTable {
    /// A table with these column titles and no rows.
    #[must_use]
    pub(crate) fn new(head: &[&str]) -> Self {
        Self {
            head: head
                .iter()
                .map(|title| TableCell::from_text(title))
                .collect(),
            rows: Vec::new(),
        }
    }

    /// Adds a row.
    pub fn push_row(&mut self, row: Vec<TableCell>) {
        self.rows.push(row);
    }

    /// Whether the table has no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The table as the step summary's Markdown.
    #[must_use]
    pub fn render_markdown(&self) -> String {
        self.to_string()
    }
}

impl Display for MarkdownTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", TableLine(&self.head))?;
        let rule = vec![TableCell::from_text("---"); self.head.len()];
        writeln!(f, "{}", TableLine(&rule))?;
        self.rows
            .iter()
            .try_for_each(|row| writeln!(f, "{}", TableLine(row)))
    }
}

#[cfg(test)]
mod tests;
