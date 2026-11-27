//! Markdown tables for the step summary.

mod cell;
mod line;

use std::fmt::{self, Display};

pub use self::cell::Cell;
use self::line::Line;
use crate::actions::protocol::Markdown;

/// A Markdown table: a header, then a row per entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// The column titles.
    head: Vec<Cell>,
    /// The rows, each as wide as the head.
    rows: Vec<Vec<Cell>>,
}

impl Table {
    /// A table with these column titles and no rows.
    #[must_use]
    pub(crate) fn new(head: &[&str]) -> Self {
        Self {
            head: head.iter().map(|title| Cell::text(title)).collect(),
            rows: Vec::new(),
        }
    }

    /// Adds a row.
    pub fn push(&mut self, row: Vec<Cell>) {
        self.rows.push(row);
    }

    /// Whether the table has no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The table as the step summary's Markdown.
    #[must_use]
    pub fn markdown(&self) -> Markdown {
        Markdown::from(self.to_string())
    }
}

impl Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", Line(&self.head))?;
        let rule = vec![Cell::text("---"); self.head.len()];
        writeln!(f, "{}", Line(&rule))?;
        self.rows
            .iter()
            .try_for_each(|row| writeln!(f, "{}", Line(row)))
    }
}

#[cfg(test)]
mod tests;
