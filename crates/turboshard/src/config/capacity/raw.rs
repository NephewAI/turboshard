//! A capacity as written, and how it becomes a probe.

use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use turboshard_plan::{EnvVar, Label, RunnerReserve};

use super::{Capacity, CapacityError, Probe};
use crate::config::text::RunnerGroup;

/// A capacity as written: every key optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
struct RawCapacity {
    /// An org runner group.
    #[serde(skip_serializing_if = "Option::is_none")]
    runner_group: Option<RunnerGroup>,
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

impl TryFrom<RawCapacity> for Capacity {
    type Error = CapacityError;

    fn try_from(raw: RawCapacity) -> Result<Self, CapacityError> {
        let repo = raw.repo_runners.unwrap_or(false);
        let probe = match (raw.runner_group, repo) {
            (None, false) => Err(CapacityError::NoProbe),
            (Some(_), true) => Err(CapacityError::TwoProbes),
            (Some(group), false) => Ok(Probe::RunnerGroup(group)),
            (None, true) => Ok(Probe::RepoRunners),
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

impl From<&Capacity> for RawCapacity {
    fn from(capacity: &Capacity) -> Self {
        let (runner_group, repo_runners) = match &capacity.probe {
            Probe::RunnerGroup(group) => (Some(group.clone()), None),
            Probe::RepoRunners => (None, Some(true)),
        };
        Self {
            runner_group,
            repo_runners,
            labels: capacity.labels.clone(),
            token_env: capacity.token_env.clone(),
            reserve: capacity.reserve,
        }
    }
}

impl Serialize for Capacity {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        RawCapacity::from(self).serialize(out)
    }
}

impl<'de> Deserialize<'de> for Capacity {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawCapacity::deserialize(de)?;
        Self::try_from(raw).map_err(de::Error::custom)
    }
}
