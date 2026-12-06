//! The fixed fleets of a profile, and how many runners each has free.

use std::collections::BTreeMap;
use std::time::Duration;

use turboshard_plan::{FreeFleet, FreeRunners, PoolName, ProbeResult};

use super::hub::WorkflowHub;
use crate::actions::api::fleet::{FleetSource, RunnerFleet};
use crate::environment::ProcessEnvironment;
use secrecy::SecretString;
use turboshard_config::{CapacityProbe as ConfigProbe, FleetProbe};

/// The most time one fleet probe gets.
const PROBE: Duration = Duration::from_millis(800);

/// Free runners per fixed fleet; a fleet that can't be asked counts none.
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
            let result = answers.remove(each.pool).unwrap_or(ProbeResult::Failed);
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

/// What to ask for one fleet, and with which token.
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
    let token = secret.map(|secret| SecretString::from(secret.as_ref()));
    RunnerFleet { probe, token }
}
