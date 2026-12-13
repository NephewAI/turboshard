//! The capacity settings of a fixed runner fleet and the probe that counts its
//! free runners.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, Label, NoStrays, RunnerReserve};

use crate::capability::hook_output::HookOutput;
use crate::capability::must_be_true::MustBeTrue;

/// # Capacity Probe Kind
///
/// The question a fleet probe asks GitHub to count free runners: an org runner
/// group or the repository's own runners.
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
    /// Counts the runners of the named organization runner group.
    RunnerGroup(#[generator(crate::generated_text::generate_text())] String),
    /// Counts the repository's own runners; written as `repo-runners: true`.
    RepoRunners(MustBeTrue),
}

/// # Fixed Fleet Capacity
///
/// Describes a fixed fleet, meaning runners that every run shares, and the
/// single probe that counts its free runners.
///
/// # Examples
///
/// ```
/// use turboshard_config::{RunnerCapacity, CapacityProbe};
///
/// let yaml = "repo-runners: true";
/// let capacity: RunnerCapacity = serde_saphyr::from_str(yaml).unwrap();
/// assert!(matches!(capacity.probe, CapacityProbe::RepoRunners(_)));
/// let both = "repo-runners: true\nrunner-group: box";
/// assert!(serde_saphyr::from_str::<RunnerCapacity>(both).is_err());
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
    /// The probe that counts free runners, written as `runner-group` or
    /// `repo-runners`.
    #[serde(flatten)]
    pub probe: CapacityProbe,
    /// Labels a runner must carry all of to count; empty means every runner
    /// counts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub labels: Vec<Label>,
    /// The environment variable that holds the probe's GitHub token; `None`
    /// means `github-token`, unless `token-from` is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_env: Option<EnvVar>,
    /// The plan hook output, as `<hook>.<output>`, that holds the probe's
    /// GitHub token; the probe waits for that hook. `None` means the token
    /// that `token-env` or `github-token` gives. It excludes `token-env`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_from: Option<HookOutput>,
    /// The number of free runners the planner leaves unclaimed.
    #[serde(default)]
    pub reserve: RunnerReserve,
    /// Rejects any key the struct does not name.
    #[serde(flatten, skip_serializing)]
    #[schemars(skip)]
    strays: NoStrays,
}

impl RunnerCapacity {
    /// # Queue Labels
    ///
    /// Returns the labels that identify the jobs queued for this fleet: its
    /// `labels`, or else the runner group's name, which is the label a job asks
    /// the group's runners by. A repository fleet without labels has none, so
    /// no queued job is attributed to it.
    #[must_use]
    pub fn queue_labels(&self) -> Vec<Label> {
        match &self.probe {
            _ if !self.labels.is_empty() => self.labels.clone(),
            CapacityProbe::RunnerGroup(group) => {
                vec![Label::from(group.clone())]
            }
            CapacityProbe::RepoRunners(_) => Vec::new(),
        }
    }
}

#[cfg(test)]
mod capacity_tests;
