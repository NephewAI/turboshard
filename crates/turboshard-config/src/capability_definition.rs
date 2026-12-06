//! What a task can need: a host trait, or steps the shard runs.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};
use turboshard_plan::{CapName, NoStrays};

use super::model::NonEmpty;
use super::must_be_true::MustBeTrue;
use super::setup_step::SetupStep;

/// How a capability is had: by the runner, or by steps a shard runs.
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
#[serde(rename_all = "kebab-case")]
pub enum CapabilitySource {
    /// The runner has it already: `host: true`.
    Host(MustBeTrue),
    /// A shard sets it up with workflow steps.
    Steps(NonEmpty<Vec<SetupStep>>),
}

/// A capability: a host trait or steps, with the timing of its setup.
///
/// # Examples
///
/// ```
/// use turboshard_config::{CapabilityDefinition, CapabilitySource};
///
/// let host: CapabilityDefinition =
///     serde_yaml_ng::from_str("host: true").unwrap();
/// assert!(matches!(host.kind, CapabilitySource::Host(_)));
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
#[serde(rename_all = "kebab-case")]
#[schemars(rename = "Capability")]
pub struct CapabilityDefinition {
    /// `host: true`, or `steps`.
    #[serde(flatten)]
    pub kind: CapabilitySource,
    /// Steps run at the shard's end, after its tasks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub post: Vec<SetupStep>,
    /// Setups this one starts after.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub after: Vec<CapName>,
    /// What the setup takes, for planning.
    #[serde(default, skip_serializing_if = "Duration::is_zero")]
    #[serde_as(as = "DurationSeconds")]
    #[generator((0..3_600u64).map_gen(Duration::from_secs))]
    pub setup_seconds: Duration,
    /// Refuses any other key.
    #[serde(flatten, skip_serializing)]
    #[schemars(skip)]
    strays: NoStrays,
}

#[cfg(test)]
mod tests;
