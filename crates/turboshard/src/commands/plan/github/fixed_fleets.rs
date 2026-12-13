//! The probes that count how many runners each fixed fleet of a profile has
//! free.

use std::collections::BTreeMap;

use futures::future::join_all;
use secrecy::SecretString;
use turboshard_plan::{FreeRunners, PoolName};

use super::fleet_survey::FleetSurvey;
use super::hub::WorkflowHub;
use crate::commands::plan::hooks::PlanHooks;
use crate::environment::ProcessEnvironment;
use crate::github::fleet::{FleetSource, RunnerFleet};
use turboshard_config::{CapacityProbe as ConfigProbe, FleetProbe};

/// Counts the free runners of each fixed fleet by probing GitHub, less the jobs
/// that other unfinished runs of the workflow have queued; a fleet that cannot
/// be probed, or every fleet when the queue cannot be read, counts as having
/// none. A fleet whose token comes from a plan hook is probed once that hook
/// has finished.
#[tracing::instrument(level = "debug", skip_all)]
pub(in crate::commands::plan) async fn count_free_runners(
    environment: &ProcessEnvironment,
    probes: &[FleetProbe<'_>],
    hub: Option<&WorkflowHub>,
    hooks: &PlanHooks,
) -> BTreeMap<PoolName, FreeRunners> {
    let run = environment.guaranteed.run_id;
    let survey = match hub {
        Some(hub) => {
            let fleets = join_all(probes.iter().map(|each| async {
                let fleet = build_fleet_request(environment, hooks, each);
                (each.pool.clone(), fleet.await)
            }));
            FleetSurvey::ask_github(fleets, probes, run, hub).await
        }
        None => FleetSurvey::default(),
    };
    survey.count_free(probes)
}

/// Builds the probe request for one fleet, using the token that the pool's
/// plan hook provides with `token-from`, else its `token-env` secret, when
/// set.
async fn build_fleet_request(
    environment: &ProcessEnvironment,
    hooks: &PlanHooks,
    each: &FleetProbe<'_>,
) -> RunnerFleet {
    let probe = match &each.capacity.probe {
        ConfigProbe::RunnerGroup(group) => {
            FleetSource::RunnerGroup(group.clone())
        }
        ConfigProbe::RepoRunners(_) => FleetSource::RepoRunners,
    };
    let token = match &each.capacity.token_from {
        Some(from) => hooks.read_secret_output(from).await,
        None => read_token_env(environment, each),
    };
    RunnerFleet { probe, token }
}

/// Reads the pool's `token-env` secret, or warns that it is unset.
fn read_token_env(
    environment: &ProcessEnvironment,
    each: &FleetProbe<'_>,
) -> Option<SecretString> {
    each.capacity.token_env.as_ref().and_then(|name| {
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
    })
}
