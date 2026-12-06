//! A capability as written, and how it becomes a host or steps.

use std::time::Duration;

use serde::Deserialize;
use serde_with::{DurationSeconds, serde_as};
use turboshard_plan::CapName;

use super::setup_timing::SetupTiming;
use super::{CapabilityDefinition, CapabilityError};
use crate::must_be_true::MustBeTrue;
use crate::setup_step::SetupStep;

/// What a capability file holds: `host` and `steps` are exclusive.
#[serde_as]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawCapability {
    /// `host: true`.
    host: Option<MustBeTrue>,
    /// Workflow steps.
    steps: Option<Vec<SetupStep>>,
    /// Steps run after the shard's tasks.
    post: Vec<SetupStep>,
    /// Setups to start after.
    after: Vec<CapName>,
    /// Planned setup time.
    #[serde_as(as = "Option<DurationSeconds>")]
    setup_seconds: Option<Duration>,
}

impl TryFrom<RawCapability> for CapabilityDefinition {
    type Error = CapabilityError;

    fn try_from(raw: RawCapability) -> Result<Self, CapabilityError> {
        if raw.steps.is_none() && !raw.post.is_empty() {
            return Err(CapabilityError::PostWithoutSteps);
        }
        let timing = SetupTiming {
            after: raw.after,
            seconds: raw.setup_seconds,
        };
        match (raw.host, raw.steps) {
            (None, None) => Err(CapabilityError::NoKind),
            (Some(host), None) => timing.into_host_capability(host),
            (None, Some(steps)) => {
                timing.into_steps_capability(steps, raw.post)
            }
            (Some(_), Some(_)) => Err(CapabilityError::SeveralKinds),
        }
    }
}
