//! The probes that count how many runners each fixed fleet of a profile has
//! free.

use std::collections::BTreeMap;

use turboshard_plan::{FreeRunners, PoolName};

use super::fleet_survey::FleetSurvey;
use super::hub::WorkflowHub;
use crate::environment::ProcessEnvironment;
use crate::github::fleet::{FleetSource, RunnerFleet};
use turboshard_config::{CapacityProbe as ConfigProbe, FleetProbe};

/// Counts the free runners of each fixed fleet by probing GitHub, less the jobs
/// that other unfinished runs of the workflow have queued; a fleet that cannot
/// be probed, or every fleet when the queue cannot be read, counts as having
/// none.
#[tracing::instrument(level = "debug", skip_all)]
pub(in crate::commands::plan) async fn count_free_runners(
    environment: &ProcessEnvironment,
    probes: &[FleetProbe<'_>],
    hub: Option<&WorkflowHub>,
) -> BTreeMap<PoolName, FreeRunners> {
    let run = environment.guaranteed.run_id;
    let survey = match hub {
        Some(hub) => {
            let fleets = probes.iter().map(|each| {
                (each.pool.clone(), build_fleet_request(environment, each))
            });
            FleetSurvey::ask_github(fleets, probes, run, hub).await
        }
        None => FleetSurvey::default(),
    };
    survey.count_free(probes)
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
