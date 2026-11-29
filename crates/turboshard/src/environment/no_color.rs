//! Whether colour is wanted.

use bolero_generator::TypeGenerator;

use super::var::Var;
use super::vars::Vars;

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
    pub(super) fn read(vars: &Vars) -> Self {
        let set = vars
            .get(Var::NO_COLOR)
            .is_some_and(|v| !v.as_str().is_empty());
        if set { Self::Requested } else { Self::Unset }
    }
}

#[cfg(test)]
mod tests;
