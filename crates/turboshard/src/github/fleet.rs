//! The probes of fixed runner fleets, which ask every fleet at once and give
//! each its own deadline.

use std::collections::BTreeMap;
use std::time::Duration;

use futures::TryFutureExt;
use futures::future::{join_all, ready};
use secrecy::SecretString;
use turboshard_plan::ProbeResult;

use super::deadline::run_with_deadline;
use super::{GitHubClient, GitHubError};

/// # Fleet Source
///
/// Where GitHub lists the runners of a fixed fleet: an organization runner
/// group or the repository's own runners.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FleetSource {
    /// An organization runner group, identified by its name.
    RunnerGroup(String),
    /// The runners registered to the repository.
    RepoRunners,
}

/// # Runner Fleet Probe Request
///
/// A fixed fleet of self-hosted runners whose free capacity a probe asks GitHub
/// about.
#[derive(Debug, Clone)]
pub struct RunnerFleet {
    /// Where GitHub lists the fleet's runners.
    pub probe: FleetSource,
    /// The token for this pool, read from the pool's `token-env` config key.
    /// `None` means the run's own token is used.
    pub token: Option<SecretString>,
}

impl GitHubClient {
    /// # Probe Runner Fleets
    ///
    /// Lists the runners of every fleet concurrently, each under its own
    /// `deadline`. A fleet whose probe fails or times out reports a failure
    /// result instead of failing the whole call.
    pub async fn probe_fleets<K: Ord + Send>(
        &self,
        fleets: impl IntoIterator<Item = (K, RunnerFleet)>,
        deadline: Duration,
    ) -> BTreeMap<K, ProbeResult> {
        let probes = fleets.into_iter().map(|(key, fleet)| async move {
            (key, self.probe_fleet(&fleet, deadline).await)
        });
        join_all(probes).await.into_iter().collect()
    }

    /// Lists one fleet's runners under the deadline. A failure is logged and
    /// counts as no free runners.
    async fn probe_fleet(
        &self,
        fleet: &RunnerFleet,
        deadline: Duration,
    ) -> ProbeResult {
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
                    GitHubError::TimedOut(_) => ProbeResult::TimedOut,
                    _ => ProbeResult::Failed,
                }
            },
            ProbeResult::Runners,
        )
    }
}

#[cfg(test)]
mod fleet_tests;
