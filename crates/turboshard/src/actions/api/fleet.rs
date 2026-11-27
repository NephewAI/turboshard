//! Fixed-fleet probes: each fleet asked at once, each under its own deadline.

use std::collections::BTreeMap;

use futures::future::join_all;
use tokio::time::error::Elapsed;
use tokio::time::timeout;

use super::{Deadline, GitHub, GitHubError, Runner, RunnerGroupName, Token};

/// Which runners a fleet is made of, as GitHub lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    /// An organization runner group, by name.
    RunnerGroup(RunnerGroupName),
    /// The runners registered to the repository.
    RepoRunners,
}

/// A fixed fleet to ask about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fleet {
    /// Which runners to list.
    pub probe: Probe,
    /// The pool's own token, when it names one; else the run's.
    pub token: Option<Token>,
}

/// What a probe found. `Failed` and `TimedOut` both count as none free.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FleetAnswer {
    /// Every runner of the fleet, each with its state and labels.
    Runners(Vec<Runner>),
    /// GitHub refused or could not be reached; the failure was warned about.
    Failed,
    /// No answer arrived within the deadline.
    TimedOut,
}

impl FleetAnswer {
    /// A probe GitHub could not answer, warned about.
    fn failed(error: &GitHubError) -> Self {
        tracing::warn!(%error, "a fleet probe failed, counting none free");
        Self::Failed
    }

    /// A probe that ran out of time, warned about.
    fn timed_out() -> Self {
        tracing::warn!("a fleet probe timed out, counting none free");
        Self::TimedOut
    }
}

impl From<Result<Result<Vec<Runner>, GitHubError>, Elapsed>> for FleetAnswer {
    fn from(answer: Result<Result<Vec<Runner>, GitHubError>, Elapsed>) -> Self {
        match answer {
            Ok(Ok(runners)) => Self::Runners(runners),
            Ok(Err(error)) => Self::failed(&error),
            Err(_) => Self::timed_out(),
        }
    }
}

impl GitHub {
    /// Asks about each fleet concurrently, each under `deadline`.
    pub async fn probe_fleets<K: Ord + Send>(
        &self,
        fleets: impl IntoIterator<Item = (K, Fleet)>,
        deadline: Deadline,
    ) -> BTreeMap<K, FleetAnswer> {
        let probes = fleets.into_iter().map(|(key, fleet)| async move {
            (key, self.probe_fleet(&fleet, deadline).await)
        });
        join_all(probes).await.into_iter().collect()
    }

    /// One fleet's answer, under the deadline.
    async fn probe_fleet(
        &self,
        fleet: &Fleet,
        deadline: Deadline,
    ) -> FleetAnswer {
        let github = match fleet.token.clone() {
            Some(token) => self.with_token(token),
            None => Ok(self.clone()),
        };
        match github {
            Ok(github) => timeout(deadline.0, github.list_fleet(&fleet.probe))
                .await
                .into(),
            Err(error) => FleetAnswer::failed(&error),
        }
    }

    /// The runners a probe names.
    async fn list_fleet(
        &self,
        probe: &Probe,
    ) -> Result<Vec<Runner>, GitHubError> {
        match probe {
            Probe::RunnerGroup(group) => {
                self.runner_group_runners(&self.repo().owner, group).await
            }
            Probe::RepoRunners => self.repo_runners().await,
        }
    }
}

#[cfg(test)]
mod tests;
