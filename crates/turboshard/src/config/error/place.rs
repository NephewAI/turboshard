//! A position in the config file.

use std::fmt;

use crate::actions::protocol::{Column, Line, SourcePath};
use crate::exit::Location;

/// A position as `file:line:column`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place(pub Location);

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Location { file, line, column } = &self.0;
        write!(f, "{file}:{}:{}", line.0, column.0)
    }
}

impl Place {
    /// A line and column counted from 1.
    pub(in crate::config) fn counted(
        path: &SourcePath,
        line: usize,
        column: usize,
    ) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Self(Location {
            file: path.clone(),
            line: Line(count(line)),
            column: Column(count(column)),
        })
    }
}
