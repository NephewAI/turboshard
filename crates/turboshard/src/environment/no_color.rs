//! Whether colour is wanted.

use bolero_generator::TypeGenerator;

use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;

/// Whether `NO_COLOR` asks for plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NoColor {
    /// `NO_COLOR` is set and not empty.
    Requested,
    /// Anything else.
    Unset,
}

impl From<&CapturedVars> for NoColor {
    /// Whether `NO_COLOR` asks for plain text: set, and not empty.
    fn from(vars: &CapturedVars) -> Self {
        let set = vars
            .get_value(KnownVar::NO_COLOR)
            .is_some_and(|v| !v.as_str().is_empty());
        if set { Self::Requested } else { Self::Unset }
    }
}

#[cfg(test)]
mod tests;
