//! Whether colour is wanted.

use bolero_generator::TypeGenerator;

use super::var::KnownVar;
use super::vars::CapturedVars;

/// Whether `NO_COLOR` asks for plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NoColor {
    /// `NO_COLOR` is set and not empty.
    Requested,
    /// Anything else.
    Unset,
}

impl NoColor {
    /// Whether `NO_COLOR` asks for plain text: set, and not empty.
    pub(super) fn read_from_vars(vars: &CapturedVars) -> Self {
        let set = vars
            .get_value(KnownVar::NO_COLOR)
            .is_some_and(|v| !v.as_str().is_empty());
        if set { Self::Requested } else { Self::Unset }
    }
}

#[cfg(test)]
mod tests;
