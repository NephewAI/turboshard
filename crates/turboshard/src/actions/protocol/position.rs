//! Line and column numbers, and a place in a file.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use super::text::SourcePath;

/// A line number, from 1.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    TypeGenerator,
    Serialize,
    Deserialize,
)]
pub struct Line(pub u32);

/// A column number, from 1.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    TypeGenerator,
    Serialize,
    Deserialize,
)]
pub struct Column(pub u32);

impl Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Display for Column {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Where in a file something is written.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct SourcePlace {
    /// The file.
    pub file: SourcePath,
    /// The line.
    pub line: Line,
    /// The column.
    pub column: Column,
}

impl Display for SourcePlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { file, line, column } = self;
        write!(f, "{file}:{line}:{column}")
    }
}
