//! The keys a setup and a steps capability share.

use turboshard_plan::{CapName, DurationSeconds};

use super::{CapabilityError, CapabilitySetup, ResolvedCapability};
use crate::step::SetupStep;

/// The keys a setup and steps capability share, as written.
pub(super) struct SharedKeys {
    /// Setups to start after.
    pub(super) after: Vec<CapName>,
    /// Planned setup time.
    pub(super) seconds: Option<DurationSeconds>,
}

impl SharedKeys {
    /// Neither key was written.
    fn is_empty(&self) -> bool {
        self.after.is_empty() && self.seconds.is_none()
    }

    /// A host takes neither key.
    pub(super) fn into_host_capability(
        self,
    ) -> Result<ResolvedCapability, CapabilityError> {
        if self.is_empty() {
            Ok(ResolvedCapability::Host)
        } else {
            Err(CapabilityError::HostWithSetupKeys)
        }
    }

    /// A capability set up by one action.
    pub(super) fn into_action_capability(
        self,
        setup: CapabilitySetup,
    ) -> ResolvedCapability {
        ResolvedCapability::Action {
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
    ) -> Result<ResolvedCapability, CapabilityError> {
        if steps.is_empty() {
            return Err(CapabilityError::NoSteps);
        }
        Ok(ResolvedCapability::Steps {
            steps,
            post,
            after: self.after,
            setup_seconds: self.seconds.unwrap_or_default(),
        })
    }
}
