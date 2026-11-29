//! Where in a setup a check is looking.

use turboshard_plan::CapName;

/// Where in a setup a check is looking.
#[derive(Clone)]
pub(super) struct CheckPlace {
    /// The capability.
    pub(super) capability: CapName,
    /// The step, when inside one.
    pub(super) step: Option<String>,
}

impl CheckPlace {
    /// The setup itself, at no step.
    pub(super) fn build_setup_place(capability: CapName) -> Self {
        Self {
            capability,
            step: None,
        }
    }

    /// The same setup, at `step`.
    pub(super) fn with_step(&self, step: String) -> Self {
        Self {
            step: Some(step),
            ..self.clone()
        }
    }
}
