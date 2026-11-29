//! Fixed-fleet probes: each fleet asked at once, each under its own deadline.

use std::collections::BTreeMap;

use futures::TryFutureExt;
use futures::future::{join_all, ready};

use super::{Deadline, GitHub, GitHubError, Runner, Token};

/// Which runners a fleet is made of, as GitHub lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    /// An organization runner group, by name.
    RunnerGroup(String),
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
        let asked = async {
            let github = fleet.token.clone().map_or_else(
                || Ok(self.clone()),
                |token| self.with_token(token),
            );
            ready(github)
                .and_then(|github| async move {
                    match &fleet.probe {
                        Probe::RunnerGroup(group) => {
                            github
                                .runner_group_runners(&self.repo.owner, group)
                                .await
                        }
                        Probe::RepoRunners => github.repo_runners().await,
                    }
                })
                .await
        };
        deadline.run(asked).await.map_or_else(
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
