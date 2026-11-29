//! Every problem the names in a config have, reported together.

use std::fmt;

use super::resolve::UnknownName;

/// Every problem the names in a config have, reported together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigProblems(pub Vec<UnknownName>);

impl fmt::Display for ConfigProblems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.as_slice() {
            [only] => only.fmt(f),
            many => {
                write!(f, "{} problems in the config", many.len())?;
                many.iter().try_for_each(|each| write!(f, "\n  - {each}"))
            }
        }
    }
}
