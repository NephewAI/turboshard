//! Where in a setup a check is looking.

use turboshard_plan::CapName;

use crate::actions::setups::spec::StepId;

/// Where in a setup a check is looking.
#[derive(Clone)]
pub(super) struct Place {
    /// The capability.
    pub(super) capability: CapName,
    /// The step, when inside one.
    pub(super) step: Option<StepId>,
}

impl Place {
    /// The setup itself, at no step.
    pub(super) fn setup(capability: CapName) -> Self {
        Self {
            capability,
            step: None,
        }
    }

    /// The same setup, at `step`.
    pub(super) fn at(&self, step: StepId) -> Self {
        Self {
            step: Some(step),
            ..self.clone()
        }
    }
}
