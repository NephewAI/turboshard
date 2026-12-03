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

impl From<&Rendered> for OverlayCondition {
    /// The condition a rendered `when` reads as.
    fn from(rendered: &Rendered) -> Self {
        rendered.0.parse().unwrap_or(Self::Skipped)
    }
}
