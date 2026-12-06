//! Fixed-fleet probes: each fleet asked at once, each under its own deadline.

use std::collections::BTreeMap;
use std::time::Duration;

use futures::TryFutureExt;
use futures::future::{join_all, ready};
use secrecy::SecretString;

use super::deadline::run_with_deadline;
use super::{GitHubClient, GitHubError, RunnerRecord};

/// Which runners a fleet is made of, as GitHub lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FleetSource {
    /// An organization runner group, by name.
    RunnerGroup(String),
    /// The runners registered to the repository.
    RepoRunners,
}

/// A fixed fleet to ask about.
#[derive(Debug, Clone)]
pub struct RunnerFleet {
    /// Which runners to list.
    pub probe: FleetSource,
    /// The pool's own token, when it names one; else the run's.
    pub token: Option<SecretString>,
}

/// What a probe found. `Failed` and `TimedOut` both count as none free.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FleetAnswer {
    /// Every runner of the fleet, each with its state and labels.
    Runners(Vec<RunnerRecord>),
    /// GitHub refused or could not be reached; the failure was warned about.
    Failed,
    /// No answer arrived within the deadline.
    TimedOut,
}

impl GitHubClient {
    /// Asks about each fleet concurrently, each under `deadline`.
    pub async fn probe_fleets<K: Ord + Send>(
        &self,
        fleets: impl IntoIterator<Item = (K, RunnerFleet)>,
        deadline: Duration,
    ) -> BTreeMap<K, FleetAnswer> {
        let probes = fleets.into_iter().map(|(key, fleet)| async move {
            (key, self.probe_fleet(&fleet, deadline).await)
        });
        join_all(probes).await.into_iter().collect()
    }

    /// One fleet's answer, under the deadline.
    async fn probe_fleet(
        &self,
        fleet: &RunnerFleet,
        deadline: Duration,
    ) -> FleetAnswer {
        let asked = async {
            let github = fleet.token.clone().map_or_else(
                || Ok(self.clone()),
                |token| self.with_token(token),
            );
            ready(github)
                .and_then(|github| async move {
                    match &fleet.probe {
                        FleetSource::RunnerGroup(group) => {
                            github
                                .runner_group_runners(&self.repo.owner, group)
                                .await
                        }
                        FleetSource::RepoRunners => github.repo_runners().await,
                    }
                })
                .await
        };
        run_with_deadline(deadline, asked).await.map_or_else(
            |error| {
                tracing::warn!(%error, "a fleet probe failed, none free");
                match error {
                    GitHubError::TimedOut(_) => FleetAnswer::TimedOut,
                    _ => FleetAnswer::Failed,
                }
            },
            FleetAnswer::Runners,
        )
    }
}

#[cfg(test)]
mod tests;
