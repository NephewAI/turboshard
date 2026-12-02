//! A capacity as written, and how it becomes a probe.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, Label, RunnerReserve};

use super::{CapacityError, CapacityProbe, RunnerCapacity};

/// A fixed fleet: exactly one of `runner-group` and `repo-runners`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawCapacity {
    /// An org runner group.
    #[serde(skip_serializing_if = "Option::is_none")]
    runner_group: Option<String>,
    /// The repository's runners.
    #[serde(skip_serializing_if = "Option::is_none")]
    repo_runners: Option<bool>,
    /// Labels a runner must carry.
    labels: Vec<Label>,
    /// The probe token's variable; empty means none.
    #[serde(skip_serializing_if = "Option::is_none")]
    token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    reserve: RunnerReserve,
}

impl TryFrom<RawCapacity> for RunnerCapacity {
    type Error = CapacityError;

    fn try_from(raw: RawCapacity) -> Result<Self, CapacityError> {
        let repo = raw.repo_runners.unwrap_or(false);
        let probe = match (raw.runner_group, repo) {
            (None, false) => Err(CapacityError::NoProbe),
            (Some(_), true) => Err(CapacityError::TwoProbes),
            (Some(group), false) => Ok(CapacityProbe::RunnerGroup(group)),
            (None, true) => Ok(CapacityProbe::RepoRunners),
        }?;
        let token_env = raw.token_env.filter(|name| !name.0.is_empty());
        Ok(Self {
            probe,
            labels: raw.labels,
            token_env,
            reserve: raw.reserve,
        })
    }
}

impl From<RunnerCapacity> for RawCapacity {
    fn from(capacity: RunnerCapacity) -> Self {
        let (runner_group, repo_runners) = match capacity.probe {
            CapacityProbe::RunnerGroup(group) => (Some(group), None),
            CapacityProbe::RepoRunners => (None, Some(true)),
        };
        Self {
            runner_group,
            repo_runners,
            labels: capacity.labels,
            token_env: capacity.token_env,
            reserve: capacity.reserve,
        }
    }
}
