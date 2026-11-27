//! Setup problems, each with its place in the config.

use std::fmt;

use super::Recipes;
use crate::actions::setups::{CheckError, CheckErrors};
use crate::config::Loaded;
use crate::exit::Location;

/// One setup problem and where the config has the setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    /// The config's file, line and column.
    pub at: Location,
    /// The problem.
    pub error: CheckError,
}

/// Every setup problem, each at its place in the config.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub struct SetupProblems(pub Vec<Located>);

impl fmt::Display for SetupProblems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut found = self.0.iter();
        if let Some(first) = found.next() {
            write!(f, "{first}")?;
        }
        found.try_for_each(|each| write!(f, "\n{each}"))
    }
}

impl fmt::Display for Located {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Location { file, line, column } = &self.at;
        write!(f, "{}, at {file}:{line}:{column}", self.error)
    }
}

impl SetupProblems {
    /// Where the first problem is.
    #[must_use]
    pub fn location(&self) -> Option<Location> {
        self.0.first().map(|first| first.at.clone())
    }

    /// The problems, each placed at its capability in the config's file.
    pub(super) fn placed(loaded: &Loaded, errors: CheckErrors) -> Self {
        let place = |error: CheckError| Located {
            at: Recipes::place(loaded, &error),
            error,
        };
        Self(errors.0.into_iter().map(place).collect())
    }
}
