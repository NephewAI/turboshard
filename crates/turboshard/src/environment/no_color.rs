//! The `NO_COLOR` choice, which says whether output should be plain text.

use bolero_generator::TypeGenerator;

use super::captured::CapturedVars;
use super::known::KnownVar;

/// # No-Color Request
///
/// Whether the `NO_COLOR` variable asks for plain text, following the no-color
/// convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NoColor {
    /// The `NO_COLOR` variable is set and not empty.
    Requested,
    /// The `NO_COLOR` variable is unset or empty.
    Unset,
}

impl From<&CapturedVars> for NoColor {
    /// Reads `NO_COLOR` as a request for plain text when it is set and not
    /// empty.
    fn from(vars: &CapturedVars) -> Self {
        let set = vars
            .get_value(KnownVar::NO_COLOR)
            .is_some_and(|v| !v.as_str().is_empty());
        if set { Self::Requested } else { Self::Unset }
    }
}

#[cfg(test)]
mod no_color_tests;
