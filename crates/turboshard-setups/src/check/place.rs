//! This module holds the location, in a setup, that a check is looking at.

use turboshard_plan::CapName;

/// The location in a setup that a check is looking at, used to label the errors
/// it reports.
#[derive(Clone)]
pub(super) struct CheckPlace {
    /// The capability whose setup is being checked.
    pub(super) capability: CapName,
    /// The step being checked, or `None` when the check is on the setup as a
    /// whole.
    pub(super) step: Option<String>,
}

impl From<CapName> for CheckPlace {
    /// Places the check on the setup itself, at no step.
    fn from(capability: CapName) -> Self {
        Self {
            capability,
            step: None,
        }
    }
}

impl CheckPlace {
    /// Returns the same setup at the given step.
    pub(super) fn with_step(&self, step: String) -> Self {
        Self {
            step: Some(step),
            ..self.clone()
        }
    }
}
