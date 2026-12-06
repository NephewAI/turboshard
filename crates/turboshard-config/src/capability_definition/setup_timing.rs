//! The timing keys that a setup and a steps capability share.

use std::time::Duration;

use turboshard_plan::CapName;

use super::{CapabilityDefinition, CapabilityError, CapabilitySetup};
use crate::setup_step::SetupStep;

/// The `after` and `setup-seconds` keys, as written.
pub(super) struct SetupTiming {
    /// Setups to start after.
    pub(super) after: Vec<CapName>,
    /// Planned setup time.
    pub(super) seconds: Option<Duration>,
}

impl SetupTiming {
    /// Neither key was written.
    fn is_empty(&self) -> bool {
        self.after.is_empty() && self.seconds.is_none()
    }

    /// A host takes neither key.
    pub(super) fn into_host_capability(
        self,
    ) -> Result<CapabilityDefinition, CapabilityError> {
        if self.is_empty() {
            Ok(CapabilityDefinition::Host)
        } else {
            Err(CapabilityError::HostWithSetupKeys)
        }
    }

    /// A capability set up by one action.
    pub(super) fn into_action_capability(
        self,
        setup: CapabilitySetup,
    ) -> CapabilityDefinition {
        CapabilityDefinition::Action {
            setup,
            after: self.after,
            setup_seconds: self.seconds.unwrap_or_default(),
        }
    }

    /// A capability set up by steps, of which there must be one.
    pub(super) fn into_steps_capability(
        self,
        steps: Vec<SetupStep>,
        post: Vec<SetupStep>,
    ) -> Result<CapabilityDefinition, CapabilityError> {
        if steps.is_empty() {
            return Err(CapabilityError::NoSteps);
        }
        Ok(CapabilityDefinition::Steps {
            steps,
            post,
            after: self.after,
            setup_seconds: self.seconds.unwrap_or_default(),
        })
    }
}
