//! What a task can need: a host trait, or a setup the shard runs.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{CapName, DurationSeconds};

use super::step::SetupStep;
use raw::RawCapability;

mod error;
mod raw;
mod setup;
mod shared_keys;

pub use error::CapabilityError;
pub use setup::{ActionWithInputs, CapabilitySetup};

/// A capability: exactly one of a host trait, one action, or steps.
///
/// # Examples
///
/// ```
/// use turboshard_config::ResolvedCapability;
///
/// let host: ResolvedCapability =
///     serde_yaml_ng::from_str("host: true").unwrap();
/// assert_eq!(host, ResolvedCapability::Host);
/// assert!(
///     serde_yaml_ng::from_str::<ResolvedCapability>("after: [a]").is_err()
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
pub enum ResolvedCapability {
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
        setup_seconds: DurationSeconds,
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
        setup_seconds: DurationSeconds,
    },
}

#[cfg(test)]
mod tests;
