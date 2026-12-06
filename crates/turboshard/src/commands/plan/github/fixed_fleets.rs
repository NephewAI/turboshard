//! The fixed fleets of a profile, and how many runners each has free.

use std::collections::BTreeMap;
use std::time::Duration;

use turboshard_plan::{FreeFleet, FreeRunners, PoolName, ProbeResult};

use super::hub::WorkflowHub;
use crate::actions::api::fleet::{FleetSource, RunnerFleet};
use crate::actions::api::{ApiToken, CallDeadline};
use crate::environment::ProcessEnvironment;
use turboshard_config::{CapacityProbe as ConfigProbe, FleetProbe};

/// The most time one fleet probe gets.
const PROBE: Duration = Duration::from_millis(800);

/// The fixed fleets of the profile, to count free runners in.
pub(in crate::commands::plan) struct FixedFleets<'a> {
    /// Where the pools' tokens are.
    pub(in crate::commands::plan) environment: &'a ProcessEnvironment,
    /// The profile's fixed fleets.
    pub(in crate::commands::plan) probes: &'a [FleetProbe<'a>],
}

impl FixedFleets<'_> {
    /// Free runners per fixed fleet; a fleet that can't be asked counts none.
    #[tracing::instrument(level = "debug", skip_all)]
    pub(in crate::commands::plan) async fn count_free_runners(
        &self,
        hub: Option<&WorkflowHub>,
    ) -> BTreeMap<PoolName, FreeRunners> {
        let mut answers = match hub {
            Some(hub) => {
                let asked = self.probes.iter().map(|each| {
                    (each.pool.clone(), self.build_fleet_request(each))
                });
                hub.client.probe_fleets(asked, CallDeadline(PROBE)).await
            }
            None => BTreeMap::new(),
        };
        self.probes
            .iter()
            .map(|each| {
                let answer = answers.remove(each.pool);
                let probed =
                    answer.map_or(ProbeResult::Failed, ProbeResult::from);
                let free = FreeFleet::count_free(
                    each.pool,
                    probed,
                    &each.capacity.labels,
                    each.capacity.reserve,
                );
                (free.pool, free.runners)
            })
            .collect()
    }

    /// What to ask for one fleet, and with which token.
    fn build_fleet_request(&self, each: &FleetProbe<'_>) -> RunnerFleet {
        let probe = match &each.capacity.probe {
            ConfigProbe::RunnerGroup(group) => {
                FleetSource::RunnerGroup(group.clone())
            }
            ConfigProbe::RepoRunners => FleetSource::RepoRunners,
        };
        let secret = each.capacity.token_env.as_ref().and_then(|name| {
            let name = name.to_string();
            let secret = self.environment.read_secret(&name);
            if secret.is_none() {
                tracing::warn!(
                    pool = %each.pool,
                    "the pool's token-env `{name}` is unset, so its probe uses \
                     github-token"
                );
            }
            secret
        });
        let token = secret.map(|secret| ApiToken(secret.as_ref().to_owned()));
        RunnerFleet { probe, token }
    }
}
