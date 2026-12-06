//! What a task can need: a host trait, or steps the shard runs.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use raw_capability::RawCapability;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};
use turboshard_plan::CapName;

use super::must_be_true::MustBeTrue;
use super::setup_step::SetupStep;

mod capability_error;
mod raw_capability;
mod setup_timing;

pub use capability_error::CapabilityError;

/// A capability: exactly one of a host trait or steps.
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
    /// The runner has it already.
    Host {
        /// `host: true`.
        host: MustBeTrue,
    },
    /// A shard sets it up with workflow steps.
    Steps {
        /// The steps.
        #[schemars(length(min = 1))]
        #[generator(produce::<Vec<_>>().with().len(1usize..=2))]
        steps: Vec<SetupStep>,
        /// Steps run at the shard's end, after its tasks.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        post: Vec<SetupStep>,
        /// Setups this one starts after.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        after: Vec<CapName>,
        /// What the setup takes, for planning.
        #[serde(skip_serializing_if = "Duration::is_zero")]
        #[serde_as(as = "DurationSeconds")]
        #[generator((0..3_600u64).map_gen(Duration::from_secs))]
        setup_seconds: Duration,
    },
}

impl CapabilityDefinition {
    /// The steps a shard runs; none for a host.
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
mod tests;
