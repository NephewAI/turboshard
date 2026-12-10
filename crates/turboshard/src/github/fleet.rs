//! The probes of fixed runner fleets, which ask every fleet at once and give
//! each its own deadline.

use std::collections::BTreeMap;
use std::time::Duration;

use futures::TryFutureExt;
use futures::future::{join_all, ready};
use secrecy::{ExposeSecret as _, SecretString};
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
        let (signed, _) = fleets.into_iter().fold(
            (Vec::new(), Vec::new()),
            |(mut signed, mut made), (key, fleet)| {
                let github = self.sign_in_once_per_token(&fleet, &mut made);
                signed.push((key, fleet, github));
                (signed, made)
            },
        );
        let probes =
            signed.into_iter().map(|(key, fleet, github)| async move {
                (key, Self::probe_fleet(github, &fleet, deadline).await)
            });
        join_all(probes).await.into_iter().collect()
    }

    /// Returns this client for a fleet with no token of its own, and for a
    /// pool token the client in `made` that already signs in with it, or else
    /// a new one that it adds there, so fleets with one token share a client.
    fn sign_in_once_per_token(
        &self,
        fleet: &RunnerFleet,
        made: &mut Vec<(SecretString, Self)>,
    ) -> Result<Self, GitHubError> {
        fleet.token.as_ref().map_or_else(
            || Ok(self.clone()),
            |token| {
                let known = made
                    .iter()
                    .find(|(seen, _)| {
                        seen.expose_secret() == token.expose_secret()
                    })
                    .map(|(_, github)| github.clone());
                known.map_or_else(
                    || {
                        let github = self.with_token(token.clone())?;
                        made.push((token.clone(), github.clone()));
                        Ok(github)
                    },
                    Ok,
                )
            },
        )
    }

    /// Lists one fleet's runners under the deadline. A failure is logged and
    /// counts as no free runners.
    async fn probe_fleet(
        github: Result<Self, GitHubError>,
        fleet: &RunnerFleet,
        deadline: Duration,
    ) -> ProbeResult {
        let asked = async {
            ready(github)
                .and_then(|github| async move {
                    match &fleet.probe {
                        FleetSource::RunnerGroup(group) => {
                            github.runner_group_runners(group).await
                        }
                        FleetSource::RepoRunners => github.repo_runners().await,
                    }
                })
                .await
        };
        run_with_deadline(deadline, asked).await.map_or_else(
            |error| {
                tracing::warn!(%error, "a fleet probe failed, none free");
                ProbeResult::Unavailable
            },
            ProbeResult::Runners,
        )
    }
}

#[cfg(test)]
mod fleet_tests;
