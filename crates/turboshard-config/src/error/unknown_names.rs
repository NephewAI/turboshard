//! Every name in a config that points at nothing, reported together.

use std::fmt;

use super::unknown_name::UnknownNameError;

/// Every name in a config that points at nothing, reported together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownNames(pub Vec<UnknownNameError>);

impl fmt::Display for UnknownNames {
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
