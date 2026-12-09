//! The probes that count how many runners each fixed fleet of a profile has
//! free.

use std::collections::BTreeMap;
use std::time::Duration;

use turboshard_plan::{FreeFleet, FreeRunners, PoolName, ProbeResult};

use super::hub::WorkflowHub;
use crate::environment::ProcessEnvironment;
use crate::github::fleet::{FleetSource, RunnerFleet};
use turboshard_config::{CapacityProbe as ConfigProbe, FleetProbe};

/// The longest time one fleet probe may take before it counts as failed.
const PROBE: Duration = Duration::from_millis(800);

/// Counts the free runners of each fixed fleet by probing GitHub; a fleet that
/// cannot be probed counts as having none.
#[tracing::instrument(level = "debug", skip_all)]
pub(in crate::commands::plan) async fn count_free_runners(
    environment: &ProcessEnvironment,
    probes: &[FleetProbe<'_>],
    hub: Option<&WorkflowHub>,
) -> BTreeMap<PoolName, FreeRunners> {
    let mut answers = match hub {
        Some(hub) => {
            let asked = probes.iter().map(|each| {
                (each.pool.clone(), build_fleet_request(environment, each))
            });
            hub.client.probe_fleets(asked, PROBE).await
        }
        None => BTreeMap::new(),
    };
    probes
        .iter()
        .map(|each| {
            let result = answers
                .remove(each.pool)
                .unwrap_or(ProbeResult::Unavailable);
            let free = FreeFleet::count_free(
                each.pool,
                result,
                &each.capacity.labels,
                each.capacity.reserve,
            );
            (free.pool, free.runners)
        })
        .collect()
}

/// Builds the probe request for one fleet, using the pool's `token-env` secret
/// when it is set.
fn build_fleet_request(
    environment: &ProcessEnvironment,
    each: &FleetProbe<'_>,
) -> RunnerFleet {
    let probe = match &each.capacity.probe {
        ConfigProbe::RunnerGroup(group) => {
            FleetSource::RunnerGroup(group.clone())
        }
        ConfigProbe::RepoRunners(_) => FleetSource::RepoRunners,
    };
    let secret = each.capacity.token_env.as_ref().and_then(|name| {
        let name = name.to_string();
        let secret = environment.read_secret(&name);
        if secret.is_none() {
            tracing::warn!(
                pool = %each.pool,
                "the pool's token-env `{name}` is unset, so its probe uses \
                 github-token"
            );
        }
        secret
    });
    RunnerFleet {
        probe,
        token: secret,
    }
}
