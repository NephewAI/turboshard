//! The definition of a capability, which is either a host trait or workflow
//! steps that a shard runs.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use raw::RawCapability;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};
use turboshard_plan::CapName;

use crate::capability::must_be_true::MustBeTrue;
use crate::capability::step::SetupStep;

mod raw;
mod timing;

/// # Capability Definition
///
/// A capability that a task can need. It is either a host trait that the runner
/// already has or a list of steps that set it up.
///
/// # Examples
///
/// ```
/// use turboshard_config::CapabilityDefinition;
///
/// let host: CapabilityDefinition =
///     serde_yaml_ng::from_str("host: true").unwrap();
/// assert!(matches!(host, CapabilityDefinition::Host { .. }));
/// assert!(
///     serde_yaml_ng::from_str::<CapabilityDefinition>("after: [a]").is_err()
/// );
/// ```
#[serde_as]
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(untagged, rename_all_fields = "kebab-case", try_from = "RawCapability")]
#[schemars(rename = "Capability", !try_from)]
pub enum CapabilityDefinition {
    /// The runner has the capability already.
    Host {
        /// The marker `host: true`.
        host: MustBeTrue,
    },
    /// A shard sets the capability up with workflow steps.
    Steps {
        /// The steps that set the capability up; at least one.
        #[schemars(length(min = 1))]
        #[generator(produce::<Vec<_>>().with().len(1usize..=2))]
        steps: Vec<SetupStep>,
        /// The steps that run at the end of the shard, after its tasks; empty
        /// means none.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        post: Vec<SetupStep>,
        /// The setup capabilities that must start before this one; empty means
        /// none.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        after: Vec<CapName>,
        /// The planned duration of the setup, written in whole seconds; zero
        /// when the file leaves it out.
        #[serde(skip_serializing_if = "Duration::is_zero")]
        #[serde_as(as = "DurationSeconds")]
        #[generator((0..3_600u64).map_gen(Duration::from_secs))]
        setup_seconds: Duration,
    },
}

impl CapabilityDefinition {
    /// # Setup Steps
    ///
    /// Returns the steps a shard runs for this capability, which is empty for a
    /// host.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::CapabilityDefinition;
    ///
    /// let host: CapabilityDefinition =
    ///     serde_yaml_ng::from_str("host: true").unwrap();
    /// let run: CapabilityDefinition =
    ///     serde_yaml_ng::from_str("steps: [{ run: x }]").unwrap();
    /// assert!(host.listed_steps().is_empty());
    /// assert_eq!(run.listed_steps().len(), 1);
    /// ```
    #[must_use]
    pub fn listed_steps(&self) -> &[SetupStep] {
        match self {
            Self::Host { .. } => &[],
            Self::Steps { steps, .. } => steps,
        }
    }
}

#[cfg(test)]
mod definition_tests;
