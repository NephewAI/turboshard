//! What a task can need: a host trait, or a setup the shard runs.

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};
use turboshard_plan::{CapName, DurationSeconds};

use super::step::Step;
use raw::RawCapability;

mod error;
mod raw;
mod schema;
mod setup;

pub use error::CapabilityError;
pub use setup::{Setup, Uses};

/// A capability: exactly one of a host trait, one action, or steps.
///
/// # Examples
///
/// ```
/// use turboshard::config::Capability;
///
/// let host: Capability = serde_yaml_ng::from_str("host: true").unwrap();
/// assert_eq!(host, Capability::Host);
/// assert!(serde_yaml_ng::from_str::<Capability>("after: [a]").is_err());
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(try_from = "RawCapability", into = "RawCapability")]
pub enum Capability {
    /// The runner has it already: `host: true`.
    Host,
    /// A shard sets it up with one action.
    Action {
        /// The action.
        setup: Setup,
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
        steps: Vec<Step>,
        /// Setups this one starts after.
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        after: Vec<CapName>,
        /// What the setup takes, for planning.
        setup_seconds: DurationSeconds,
    },
}

#[cfg(test)]
mod tests;
