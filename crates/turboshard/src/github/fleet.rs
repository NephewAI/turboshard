//! The probes of fixed runner fleets, which ask every fleet at once and wait
//! for every answer.

use futures::TryFutureExt;
use futures::future::{join_all, ready};
use secrecy::{ExposeSecret as _, SecretString};
use std::collections::BTreeMap;
use std::fmt::Display;
use turboshard_plan::ProbeResult;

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
    /// Lists the runners of every fleet concurrently and waits for every
    /// answer. A fleet whose probe fails reports a failure result instead of
    /// failing the whole call.
    pub async fn probe_fleets<K: Ord + Send + Display>(
        &self,
        fleets: impl IntoIterator<Item = (K, RunnerFleet)>,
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
                let probed = Self::probe_fleet(&key, github, &fleet).await;
                (key, probed)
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

    /// Lists one fleet's runners. A failure is logged with the fleet's name and
    /// the HTTP status, and counts as no free runners.
    async fn probe_fleet(
        key: &impl Display,
        github: Result<Self, GitHubError>,
        fleet: &RunnerFleet,
    ) -> ProbeResult {
        let asked = ready(github).and_then(|github| async move {
            match &fleet.probe {
                FleetSource::RunnerGroup(group) => {
                    github.runner_group_runners(group).await
                }
                FleetSource::RepoRunners => github.repo_runners().await,
            }
        });
        asked.await.map_or_else(
            |error| {
                let status = error.status_code().map_or_else(
                    || "no HTTP status".to_owned(),
                    |status| format!("HTTP {status}"),
                );
                tracing::warn!(
                    %error,
                    "fleet {key}: the probe failed ({status}), none free"
                );
                ProbeResult::Unavailable
            },
            ProbeResult::Runners,
        )
    }
}

#[cfg(test)]
mod fleet_tests;
