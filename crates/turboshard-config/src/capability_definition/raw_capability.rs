//! A capability as written, and how it becomes one of the three kinds.

use std::time::Duration;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};
use turboshard_plan::CapName;

use super::setup_timing::SetupTiming;
use super::{CapabilityDefinition, CapabilityError, CapabilitySetup};
use crate::setup_step::SetupStep;

/// What a task can need: exactly one of `host: true`, `setup` and `steps`.
#[serde_as]
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawCapability {
    /// `host: true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    host: Option<bool>,
    /// One action.
    #[serde(skip_serializing_if = "Option::is_none")]
    setup: Option<CapabilitySetup>,
    /// Workflow steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    steps: Option<Vec<SetupStep>>,
    /// Steps run after the shard's tasks.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    post: Vec<SetupStep>,
    /// Setups to start after.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    after: Vec<CapName>,
    /// Planned setup time.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_as(as = "Option<DurationSeconds>")]
    setup_seconds: Option<Duration>,
}

impl TryFrom<RawCapability> for CapabilityDefinition {
    type Error = CapabilityError;

    fn try_from(raw: RawCapability) -> Result<Self, CapabilityError> {
        let host = raw.host.unwrap_or(false);
        if raw.steps.is_none() && !raw.post.is_empty() {
            return Err(CapabilityError::PostWithoutSteps);
        }
        let timing = SetupTiming {
            after: raw.after,
            seconds: raw.setup_seconds,
        };
        match (host, raw.setup, raw.steps) {
            (false, None, None) => Err(CapabilityError::NoKind),
            (true, None, None) => timing.into_host_capability(),
            (false, Some(setup), None) => {
                Ok(timing.into_action_capability(setup))
            }
            (false, None, Some(steps)) => {
                timing.into_steps_capability(steps, raw.post)
            }
            _ => Err(CapabilityError::SeveralKinds),
        }
    }
}

impl From<CapabilityDefinition> for RawCapability {
    fn from(capability: CapabilityDefinition) -> Self {
        match capability {
            CapabilityDefinition::Host => Self {
                host: Some(true),
                ..Self::default()
            },
            CapabilityDefinition::Action {
                setup,
                after,
                setup_seconds,
            } => Self {
                setup: Some(setup),
                after,
                setup_seconds: Some(setup_seconds),
                ..Self::default()
            },
            CapabilityDefinition::Steps {
                steps,
                post,
                after,
                setup_seconds,
            } => Self {
                steps: Some(steps),
                post,
                after,
                setup_seconds: Some(setup_seconds),
                ..Self::default()
            },
        }
    }
}
