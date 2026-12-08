//! The Markdown table that the step summaries render.

mod table_cell;

use askama::Template;

pub use self::table_cell::TableCell;

/// # Markdown Table
///
/// A Markdown table made of a header row and one row per entry, rendered into a
/// step summary.
#[derive(Debug, Clone, PartialEq, Eq, Template)]
#[template(path = "markdown_table.md.askama", escape = "none")]
pub struct MarkdownTable {
    /// The titles of the columns.
    head: Vec<TableCell>,
    /// The rows, each with one cell per column title.
    rows: Vec<Vec<TableCell>>,
}

impl MarkdownTable {
    /// Creates a table with the given column titles and no rows.
    #[must_use]
    pub(crate) fn new(head: &[&str]) -> Self {
        Self {
            head: head.iter().map(|title| TableCell::from(*title)).collect(),
            rows: Vec::new(),
        }
    }

    /// # Push Table Row
    ///
    /// Adds a row at the bottom of the table.
    pub fn push_row(&mut self, row: Vec<TableCell>) {
        self.rows.push(row);
    }
}

#[cfg(test)]
mod markdown_table_tests;
