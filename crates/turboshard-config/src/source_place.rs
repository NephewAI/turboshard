//! Line and column numbers, and a place in a file.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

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
pub struct SourceLine(pub u32);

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
pub struct SourceColumn(pub u32);

impl SourceLine {
    /// The line after this many whole lines, saturating.
    #[must_use]
    pub(crate) fn from_zero_based(count: usize) -> Self {
        Self(u32::try_from(count).unwrap_or(u32::MAX).saturating_add(1))
    }
}

impl SourceColumn {
    /// The column after this many chars, saturating.
    #[must_use]
    pub(crate) fn from_zero_based(count: usize) -> Self {
        Self(u32::try_from(count).unwrap_or(u32::MAX).saturating_add(1))
    }
}

impl Display for SourceLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Display for SourceColumn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Where in a file something is written.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct SourcePlace {
    /// The file.
    pub file: String,
    /// The line.
    pub line: SourceLine,
    /// The column.
    pub column: SourceColumn,
}

impl Display for SourcePlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { file, line, column } = self;
        write!(f, "{file}:{line}:{column}")
    }
}
