//! The capability as the file writes it, and its conversion into a host or
//! steps capability.

use std::time::Duration;

use serde::Deserialize;
use serde_with::{DurationSeconds, serde_as};
use turboshard_plan::CapName;

use super::CapabilityDefinition;
use super::timing::SetupTiming;
use crate::ConfigError;
use crate::capability::must_be_true::MustBeTrue;
use crate::capability::step::SetupStep;

/// The keys of a capability as written; `host` and `steps` exclude each other.
#[serde_as]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawCapability {
    /// The marker `host: true`.
    host: Option<MustBeTrue>,
    /// The workflow steps that set the capability up.
    steps: Option<Vec<SetupStep>>,
    /// The steps that run after the shard's tasks.
    post: Vec<SetupStep>,
    /// The setup capabilities that must start before this one.
    after: Vec<CapName>,
    /// The planned setup duration in whole seconds.
    #[serde_as(as = "Option<DurationSeconds>")]
    setup_seconds: Option<Duration>,
}

impl TryFrom<RawCapability> for CapabilityDefinition {
    type Error = ConfigError;

    fn try_from(raw: RawCapability) -> Result<Self, ConfigError> {
        if raw.steps.is_none() && !raw.post.is_empty() {
            return Err(ConfigError::PostWithoutSteps);
        }
        let timing = SetupTiming {
            after: raw.after,
            seconds: raw.setup_seconds,
        };
        match (raw.host, raw.steps) {
            (None, None) => Err(ConfigError::CapabilityWithoutKind),
            (Some(host), None) => timing.into_host_capability(host),
            (None, Some(steps)) => {
                timing.into_steps_capability(steps, raw.post)
            }
            (Some(_), Some(_)) => Err(ConfigError::CapabilityWithBothKinds),
        }
    }
}
