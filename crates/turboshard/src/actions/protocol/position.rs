//! Line and column numbers.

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
