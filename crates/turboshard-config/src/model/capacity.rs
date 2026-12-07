//! A fixed fleet's capacity: the one probe that counts its free runners.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, Label, NoStrays, RunnerReserve};

use crate::capability::must_be_true::MustBeTrue;

/// What a fleet probe asks GitHub for.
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
pub enum CapacityProbe {
    /// The runners of an org runner group.
    RunnerGroup(#[generator(crate::generated_text::generate_text())] String),
    /// The repository's own runners: `repo-runners: true`.
    RepoRunners(MustBeTrue),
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
/// assert!(matches!(capacity.probe, CapacityProbe::RepoRunners(_)));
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
#[serde(rename_all = "kebab-case")]
#[schemars(rename = "Capacity")]
pub struct RunnerCapacity {
    /// The probe: `runner-group` or `repo-runners`.
    #[serde(flatten)]
    pub probe: CapacityProbe,
    /// Runners count only when they carry all of these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub labels: Vec<Label>,
    /// The variable holding the probe's token; left out, `github-token`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    #[serde(default)]
    pub reserve: RunnerReserve,
    /// Refuses any other key.
    #[serde(flatten, skip_serializing)]
    #[schemars(skip)]
    strays: NoStrays,
}

#[cfg(test)]
mod tests;
