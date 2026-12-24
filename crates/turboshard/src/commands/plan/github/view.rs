//! The concurrent steps that run while turbo hashes the graph: the recent-plan
//! lookup, the fleet probes and the read of the plan to defer to.

use std::collections::BTreeMap;

use tokio::sync::oneshot;
use turboshard_turbo::TurboError;

use turboshard_plan::{FleetCensus, OtherPlan, PoolName, TaskHash};

use super::cache_lookups::{
    RecentLookup, ask_cache_once_hashed, find_recent_and_ask_cache, open_lookup,
};
use super::count_free_runners;
use super::deferred_plan::find_deferred;
use super::earlier_plans::EarlierPlans;
use super::{EventFile, FoundRecentPlan, WorkflowHub};
use crate::commands::CheckoutWorkspace;
use crate::commands::plan::hooks::PlanHooks;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::environment::ProcessEnvironment;
use turboshard_config::FleetProbe;
use turboshard_plan::TraceSkip;
use turboshard_turbo::{
    CacheLookup, LoadOptions, LoadedGraph, TaskGraph, TraceFindings,
};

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
    /// Whether and how the plan uses recorded traces.
    pub(super) traces: TraceSkip,
}

impl<'a> PlanLookups<'a> {
    /// Gathers the questions for one plan.
    pub(in crate::commands::plan) const fn new(
        event: &'a EventFile,
        probes: &'a [FleetProbe<'a>],
        hooks: &'a PlanHooks,
        traces: TraceSkip,
    ) -> Self {
        Self {
            event,
            probes,
            hooks,
            traces,
        }
    }
}

/// The answers GitHub and the cache gave while turbo hashed.
pub(in crate::commands::plan) struct GitHubView {
    /// The plans of the recent runs, best first; empty when none was found.
    pub(in crate::commands::plan) recent: Vec<FoundRecentPlan>,
    /// The runners and the queue of each fixed fleet, by pool name.
    pub(in crate::commands::plan) fleets: BTreeMap<PoolName, FleetCensus>,
    /// The tasks that the run to defer to plans, or `None` when `defer-to` is
    /// unset or its plan could not be read.
    pub(in crate::commands::plan) deferred: Option<OtherPlan>,
    /// What the remote cache answered for the graph's task hashes and for the
    /// recent plans'.
    pub(in crate::commands::plan) answers: BTreeMap<TaskHash, CacheLookup>,
    /// What the traces of the newest recent runs say about the missed tasks;
    /// empty when the plan reads none.
    pub(in crate::commands::plan) findings: TraceFindings,
    /// What the recent runs and this run's previous attempt planned, or
    /// `None` when that is not known.
    pub(in crate::commands::plan) earlier: Option<EarlierPlans>,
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
    let caches = open_lookup(environment, workspace);
    let loading =
        TaskGraph::load_graph(workspace.turbo_root.clone(), options.clone());
    let hashing = PhaseTimer::time_future("hashed the task graph", loading);
    let (judging_sender, judging_receiver) = oneshot::channel();
    let (hashed, looked, fleets, deferred, ()) = tokio::join!(
        ask_cache_once_hashed(hashing, judging_sender, lookups, workspace),
        find_recent_and_ask_cache(
            hub.as_ref(),
            &caches,
            caches.open_trace_store(lookups.traces, environment),
            judging_receiver,
        ),
        count_free_runners(
            environment,
            lookups.probes,
            hub.as_ref(),
            lookups.hooks
        ),
        find_deferred(hub.as_ref(), caches.plans.as_ref(), lookups.hooks),
        options.warm_cache_connections(),
    );
    let (graph, answers) = hashed?;
    Ok((
        graph,
        GitHubView::assemble(looked, answers, fleets, deferred),
    ))
}

impl GitHubView {
    /// Joins what the lookups found: the recent runs, the cache answers for the
    /// graph and the recent plans, the fleets and the plan to defer to.
    fn assemble(
        looked: RecentLookup,
        answers: BTreeMap<TaskHash, CacheLookup>,
        fleets: BTreeMap<PoolName, FleetCensus>,
        deferred: Option<OtherPlan>,
    ) -> Self {
        Self {
            recent: looked.recent,
            fleets,
            deferred,
            answers: answers.into_iter().chain(looked.answers).collect(),
            findings: looked.findings,
            earlier: looked.earlier,
        }
    }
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
