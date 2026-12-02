//! A fixed fleet's capacity: the one probe that counts its free runners.

use bolero_generator::{TypeGenerator, produce};
use raw::RawCapacity;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, Label, RunnerReserve};

mod raw;

/// What a fleet probe asks GitHub for.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum CapacityProbe {
    /// The runners of an org runner group.
    RunnerGroup(#[generator(crate::generate_text())] String),
    /// The repository's own runners.
    RepoRunners,
}

/// A fixed fleet: runners every run shares, counted by one probe.
///
/// # Examples
///
/// ```
/// use turboshard_config::{RunnerCapacity, CapacityProbe};
///
/// let yaml = "repo-runners: true";
/// let capacity: RunnerCapacity = serde_yaml_ng::from_str(yaml).unwrap();
/// assert_eq!(capacity.probe, CapacityProbe::RepoRunners);
/// let both = "repo-runners: true\nrunner-group: box";
/// assert!(serde_yaml_ng::from_str::<RunnerCapacity>(both).is_err());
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
#[serde(try_from = "RawCapacity", into = "RawCapacity")]
#[schemars(with = "RawCapacity")]
#[schemars(rename = "Capacity")]
pub struct RunnerCapacity {
    /// The probe.
    pub probe: CapacityProbe,
    /// Runners count only when they carry all of these.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub labels: Vec<Label>,
    /// The variable holding the probe's token; none uses `github-token`.
    pub token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    pub reserve: RunnerReserve,
}

/// A capacity that names no probe, or two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CapacityError {
    /// Neither.
    #[error(
        "a capacity needs a probe, and has none; \
         set `runner-group: <name>` or `repo-runners: true`, \
         or leave `capacity` out for no limit"
    )]
    NoProbe,
    /// Both.
    #[error(
        "a capacity has two probes, `runner-group` and `repo-runners`; keep one"
    )]
    TwoProbes,
}
