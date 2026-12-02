//! Whether a rendered `when` lets an overlay apply.

use std::str::FromStr;

use crate::names::Rendered;

/// Whether a rendered `when` lets an overlay apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayCondition {
    /// Neither empty nor `false`.
    Applies,
    /// Empty or `false`.
    Skipped,
}

impl FromStr for OverlayCondition {
    type Err = std::convert::Infallible;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(match raw.trim() {
            "" | "false" => Self::Skipped,
            _ => Self::Applies,
        })
    }
}

impl Rendered {
    /// Whether this, read as an overlay's `when`, lets it apply.
    #[must_use]
    pub fn as_condition(&self) -> OverlayCondition {
        self.0.parse().unwrap_or(OverlayCondition::Skipped)
    }
}
