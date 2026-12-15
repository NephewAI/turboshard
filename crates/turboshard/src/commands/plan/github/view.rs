//! The concurrent steps that run while turbo hashes the graph: the recent-plan
//! lookup, the fleet probes and the read of the plan to defer to.

use std::collections::BTreeMap;
use turboshard_turbo::TurboError;

use turboshard_plan::{FreeRunners, OtherPlan, PoolName, TaskHash};

use super::cache_lookups::{
    ask_cache_once_hashed, find_recent_and_ask_cache, open_lookup,
};
use super::deferred_plan::find_deferred;
use super::{EventFile, FoundRecentPlan, WorkflowHub, count_free_runners};
use crate::commands::CheckoutWorkspace;
use crate::commands::plan::hooks::PlanHooks;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::environment::ProcessEnvironment;
use turboshard_config::FleetProbe;
use turboshard_turbo::{CacheLookup, LoadOptions, LoadedGraph, TaskGraph};

/// The questions the plan asks GitHub and the cache while turbo hashes.
pub(in crate::commands::plan) struct PlanLookups<'a> {
    /// The event that started the run, which names the repository's default
    /// branch.
    event: &'a EventFile,
    /// The fleet probes of the selected profile.
    probes: &'a [FleetProbe<'a>],
    /// The plan hooks, which name the run to defer to and may provide a
    /// fleet's token.
    hooks: &'a PlanHooks,
}

impl<'a> PlanLookups<'a> {
    /// Gathers the questions for one plan.
    pub(in crate::commands::plan) const fn new(
        event: &'a EventFile,
        probes: &'a [FleetProbe<'a>],
        hooks: &'a PlanHooks,
    ) -> Self {
        Self {
            event,
            probes,
            hooks,
        }
    }
}

/// The answers GitHub and the cache gave while turbo hashed.
pub(in crate::commands::plan) struct GitHubView {
    /// The plan of a recent run, or `None` when none was found.
    pub(in crate::commands::plan) recent: Option<FoundRecentPlan>,
    /// The number of free runners of each fixed fleet, by pool name.
    pub(in crate::commands::plan) free: BTreeMap<PoolName, FreeRunners>,
    /// The tasks that the run to defer to plans, or `None` when `defer-to` is
    /// unset or its plan could not be read.
    pub(in crate::commands::plan) deferred: Option<OtherPlan>,
    /// What the remote cache answered for the graph's task hashes and for the
    /// recent plan's.
    pub(in crate::commands::plan) answers: BTreeMap<TaskHash, CacheLookup>,
}

/// Hashes the graph while the recent plan, the fleets and the plan to defer to
/// are looked up.
pub(in crate::commands::plan) async fn hash_and_look_up(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
    options: &LoadOptions,
    lookups: &PlanLookups<'_>,
) -> Result<(LoadedGraph, GitHubView), TurboError> {
    let hub = connect_hub(environment, lookups);
    let lookup = open_lookup(environment, workspace);
    let loading =
        TaskGraph::load_graph(workspace.turbo_root.clone(), options.clone());
    let hashing = PhaseTimer::time_future("hashed the task graph", loading);
    let (hashed, (recent, recent_answers), free, deferred, ()) = tokio::join!(
        ask_cache_once_hashed(hashing),
        find_recent_and_ask_cache(hub.as_ref(), lookup.as_ref()),
        count_free_runners(
            environment,
            lookups.probes,
            hub.as_ref(),
            lookups.hooks
        ),
        find_deferred(hub.as_ref(), lookup.as_ref(), lookups.hooks),
        options.warm_cache_connections(),
    );
    let (graph, answers) = hashed?;
    Ok((
        graph,
        GitHubView {
            recent,
            free,
            deferred,
            answers: answers.into_iter().chain(recent_answers).collect(),
        },
    ))
}

/// Connects to GitHub, or logs a warning and returns `None` when it cannot be
/// asked.
fn connect_hub(
    environment: &ProcessEnvironment,
    lookups: &PlanLookups<'_>,
) -> Option<WorkflowHub> {
    let hub = WorkflowHub::connect_to_github(environment, lookups.event);
    hub.inspect_err(|error| {
        tracing::warn!(
            "GitHub can't be asked, so no recent plan, no fleet counts and \
             nothing deferred: {error}"
        );
    })
    .ok()
}
