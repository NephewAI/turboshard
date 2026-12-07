//! The `after` and `setup-seconds` keys that only a steps capability accepts.

use std::time::Duration;

use turboshard_plan::CapName;

use super::CapabilityDefinition;
use crate::ConfigError;
use crate::capability::must_be_true::MustBeTrue;
use crate::capability::step::SetupStep;

/// The `after` and `setup-seconds` keys of a capability, as written.
pub(super) struct SetupTiming {
    /// The setup capabilities that must start before this one.
    pub(super) after: Vec<CapName>,
    /// The planned setup duration; `None` when the file leaves it out.
    pub(super) seconds: Option<Duration>,
}

impl SetupTiming {
    /// Returns whether the file wrote neither key.
    fn is_empty(&self) -> bool {
        self.after.is_empty() && self.seconds.is_none()
    }

    /// Builds a host capability, which fails when either timing key is present.
    pub(super) fn into_host_capability(
        self,
        host: MustBeTrue,
    ) -> Result<CapabilityDefinition, ConfigError> {
        if self.is_empty() {
            Ok(CapabilityDefinition::Host { host })
        } else {
            Err(ConfigError::HostWithSetupKeys)
        }
    }

    /// Builds a steps capability, which fails when the list of steps is empty.
    pub(super) fn into_steps_capability(
        self,
        steps: Vec<SetupStep>,
        post: Vec<SetupStep>,
    ) -> Result<CapabilityDefinition, ConfigError> {
        if steps.is_empty() {
            return Err(ConfigError::NoSteps);
        }
        Ok(CapabilityDefinition::Steps {
            steps,
            post,
            after: self.after,
            setup_seconds: self.seconds.unwrap_or_default(),
        })
    }
}
