//! A fixed fleet's capacity: the one probe that counts its free runners.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, Label};

use super::text::RunnerGroup;

mod raw;
mod schema;

/// Free runners to leave unclaimed.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct Slots(#[generator(0..5u16)] pub u16);

/// What a fleet probe asks GitHub for.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum Probe {
    /// The runners of an org runner group.
    RunnerGroup(RunnerGroup),
    /// The repository's own runners.
    RepoRunners,
}

/// A fixed fleet: runners every run shares, counted by one probe.
///
/// # Examples
///
/// ```
/// use turboshard::config::{Capacity, Probe};
///
/// let yaml = "repo-runners: true";
/// let capacity: Capacity = serde_yaml_ng::from_str(yaml).unwrap();
/// assert_eq!(capacity.probe, Probe::RepoRunners);
/// let both = "repo-runners: true\nrunner-group: box";
/// assert!(serde_yaml_ng::from_str::<Capacity>(both).is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Capacity {
    /// The probe.
    pub probe: Probe,
    /// Runners count only when they carry all of these.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub labels: Vec<Label>,
    /// The variable holding the probe's token; none uses `github-token`.
    pub token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    pub reserve: Slots,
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
