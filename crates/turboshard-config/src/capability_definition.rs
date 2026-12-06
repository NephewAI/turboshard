//! What a task can need: a host trait, or a setup the shard runs.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::CapName;

use super::setup_step::SetupStep;
use raw_capability::RawCapability;

mod capability_error;
mod capability_setup;
mod raw_capability;
mod setup_timing;

pub use capability_error::CapabilityError;
pub use capability_setup::{ActionWithInputs, CapabilitySetup};

/// A capability: exactly one of a host trait, one action, or steps.
///
/// # Examples
///
/// ```
/// use turboshard_config::CapabilityDefinition;
///
/// let host: CapabilityDefinition =
///     serde_yaml_ng::from_str("host: true").unwrap();
/// assert_eq!(host, CapabilityDefinition::Host);
/// assert!(
///     serde_yaml_ng::from_str::<CapabilityDefinition>("after: [a]").is_err()
/// );
/// ```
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
#[serde(try_from = "RawCapability", into = "RawCapability")]
#[schemars(with = "RawCapability")]
#[schemars(rename = "Capability")]
pub enum CapabilityDefinition {
    /// The runner has it already: `host: true`.
    Host,
    /// A shard sets it up with one action.
    Action {
        /// The action.
        setup: CapabilitySetup,
        /// Setups this one starts after.
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        after: Vec<CapName>,
        /// What the setup takes, for planning.
        #[generator((0..3_600u64).map_gen(Duration::from_secs))]
        setup_seconds: Duration,
    },
    /// A shard sets it up with workflow steps.
    Steps {
        /// The steps.
        #[generator(produce::<Vec<_>>().with().len(1usize..=2))]
        steps: Vec<SetupStep>,
        /// Steps run at the shard's end, after its tasks.
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        post: Vec<SetupStep>,
        /// Setups this one starts after.
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        after: Vec<CapName>,
        /// What the setup takes, for planning.
        #[generator((0..3_600u64).map_gen(Duration::from_secs))]
        setup_seconds: Duration,
    },
}

#[cfg(test)]
mod tests;
