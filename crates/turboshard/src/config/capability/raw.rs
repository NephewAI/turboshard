//! A capability as written, and how it becomes one of the three kinds.

use serde::{Deserialize, Serialize};
use turboshard_plan::{CapName, DurationSeconds};

use super::{Capability, CapabilityError, Setup};
use crate::config::step::Step;

/// A capability as written: every key optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawCapability {
    /// `host: true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    host: Option<bool>,
    /// One action.
    #[serde(skip_serializing_if = "Option::is_none")]
    setup: Option<Setup>,
    /// Workflow steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    steps: Option<Vec<Step>>,
    /// Setups to start after.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    after: Vec<CapName>,
    /// Planned setup time.
    #[serde(skip_serializing_if = "Option::is_none")]
    setup_seconds: Option<DurationSeconds>,
}

/// The keys a setup and steps capability share, as written.
struct Timing {
    /// Setups to start after.
    after: Vec<CapName>,
    /// Planned setup time.
    seconds: Option<DurationSeconds>,
}

impl Timing {
    /// Neither key was written.
    fn is_empty(&self) -> bool {
        self.after.is_empty() && self.seconds.is_none()
    }

    /// A host takes neither key.
    fn host(self) -> Result<Capability, CapabilityError> {
        if self.is_empty() {
            Ok(Capability::Host)
        } else {
            Err(CapabilityError::HostWithSetupKeys)
        }
    }

    /// A capability set up by one action.
    fn action(self, setup: Setup) -> Capability {
        Capability::Action {
            setup,
            after: self.after,
            setup_seconds: self.seconds.unwrap_or_default(),
        }
    }

    /// A capability set up by steps, of which there must be one.
    fn steps(self, steps: Vec<Step>) -> Result<Capability, CapabilityError> {
        if steps.is_empty() {
            return Err(CapabilityError::NoSteps);
        }
        Ok(Capability::Steps {
            steps,
            after: self.after,
            setup_seconds: self.seconds.unwrap_or_default(),
        })
    }
}

impl TryFrom<RawCapability> for Capability {
    type Error = CapabilityError;

    fn try_from(raw: RawCapability) -> Result<Self, CapabilityError> {
        let host = raw.host.unwrap_or(false);
        let timing = Timing {
            after: raw.after,
            seconds: raw.setup_seconds,
        };
        match (host, raw.setup, raw.steps) {
            (false, None, None) => Err(CapabilityError::Nothing),
            (true, None, None) => timing.host(),
            (false, Some(setup), None) => Ok(timing.action(setup)),
            (false, None, Some(steps)) => timing.steps(steps),
            _ => Err(CapabilityError::Several),
        }
    }
}

impl From<&Capability> for RawCapability {
    fn from(capability: &Capability) -> Self {
        match capability {
            Capability::Host => Self {
                host: Some(true),
                ..Self::default()
            },
            Capability::Action {
                setup,
                after,
                setup_seconds,
            } => Self {
                setup: Some(setup.clone()),
                after: after.clone(),
                setup_seconds: Some(*setup_seconds),
                ..Self::default()
            },
            Capability::Steps {
                steps,
                after,
                setup_seconds,
            } => Self {
                steps: Some(steps.clone()),
                after: after.clone(),
                setup_seconds: Some(*setup_seconds),
                ..Self::default()
            },
        }
    }
}
