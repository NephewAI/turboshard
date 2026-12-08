//! This module holds a line number and a column number of a file or a log, both
//! counted from 1.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

/// # Source Line Number
///
/// A line number, counted from 1.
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

/// # Source Column Number
///
/// A column number, counted from 1.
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

impl From<usize> for SourceLine {
    /// Converts a count of whole lines before the line into the line number,
    /// saturating at the maximum.
    fn from(count: usize) -> Self {
        Self(u32::try_from(count).unwrap_or(u32::MAX).saturating_add(1))
    }
}

impl From<usize> for SourceColumn {
    /// Converts a count of characters before the column into the column number,
    /// saturating at the maximum.
    fn from(count: usize) -> Self {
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

#[cfg(test)]
mod source_position_tests;
