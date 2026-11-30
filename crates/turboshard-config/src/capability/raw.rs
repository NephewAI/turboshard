//! A capability as written, and how it becomes one of the three kinds.

use serde::{Deserialize, Serialize};
use turboshard_plan::{CapName, DurationSeconds};

use super::{CapabilityError, CapabilitySetup, ResolvedCapability};
use crate::step::SetupStep;

/// A capability as written: every key optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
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
    steps: Option<Vec<SetupStep>>,
    /// Steps run after the shard's tasks.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    post: Vec<SetupStep>,
    /// Setups to start after.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    after: Vec<CapName>,
    /// Planned setup time.
    #[serde(skip_serializing_if = "Option::is_none")]
    setup_seconds: Option<DurationSeconds>,
}

/// The keys a setup and steps capability share, as written.
struct SharedKeys {
    /// Setups to start after.
    after: Vec<CapName>,
    /// Planned setup time.
    seconds: Option<DurationSeconds>,
}

impl SharedKeys {
    /// Neither key was written.
    fn is_empty(&self) -> bool {
        self.after.is_empty() && self.seconds.is_none()
    }

    /// A host takes neither key.
    fn into_host_capability(
        self,
    ) -> Result<ResolvedCapability, CapabilityError> {
        if self.is_empty() {
            Ok(ResolvedCapability::Host)
        } else {
            Err(CapabilityError::HostWithSetupKeys)
        }
    }

    /// A capability set up by one action.
    fn into_action_capability(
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
    fn into_steps_capability(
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

impl TryFrom<RawCapability> for ResolvedCapability {
    type Error = CapabilityError;

    fn try_from(raw: RawCapability) -> Result<Self, CapabilityError> {
        let host = raw.host.unwrap_or(false);
        if raw.steps.is_none() && !raw.post.is_empty() {
            return Err(CapabilityError::PostWithoutSteps);
        }
        let timing = SharedKeys {
            after: raw.after,
            seconds: raw.setup_seconds,
        };
        match (host, raw.setup, raw.steps) {
            (false, None, None) => Err(CapabilityError::Nothing),
            (true, None, None) => timing.into_host_capability(),
            (false, Some(setup), None) => {
                Ok(timing.into_action_capability(setup))
            }
            (false, None, Some(steps)) => {
                timing.into_steps_capability(steps, raw.post)
            }
            _ => Err(CapabilityError::Several),
        }
    }
}

impl From<ResolvedCapability> for RawCapability {
    fn from(capability: ResolvedCapability) -> Self {
        match capability {
            ResolvedCapability::Host => Self {
                host: Some(true),
                ..Self::default()
            },
            ResolvedCapability::Action {
                setup,
                after,
                setup_seconds,
            } => Self {
                setup: Some(setup),
                after,
                setup_seconds: Some(setup_seconds),
                ..Self::default()
            },
            ResolvedCapability::Steps {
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
