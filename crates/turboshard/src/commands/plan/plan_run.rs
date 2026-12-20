//! One plan while its hooks run: the hashing and the lookups beside the hooks,
//! and the report once the hooks have answered.

use std::io::Write;
use std::sync::Arc;

use super::file::store_plan_in_cache;
use super::github::{EventFile, PlanLookups, hash_and_look_up};
use super::hooks::{HookAnswer, Hooked, PlanHooks};
use super::observations::PlanObservations;
use super::options::{load_options, pick_profile};
use super::phase_timer::PhaseTimer;
use super::report::PlanReport;
use super::request::build_request;
use super::tag_sites::TagSites;
use super::traces::TraceOutcome;
use crate::commands::stored::{PlanCache, TraceStore};
use crate::commands::{CheckoutWorkspace, PlanInputs};
use crate::environment::ProcessEnvironment;
use turboshard_config::{LoadedConfig, SelectedProfile};
use turboshard_plan::{PlanLocation, TraceSkip};
use turboshard_setups::protocol::RunnerProtocol;
use turboshard_turbo::{LoadOptions, LoadedGraph, Trace};

/// Where a plan writes: the runner's protocol and the log.
pub(super) struct PlanOutput<'a, L, F, Log> {
    /// The action outputs and the step summary.
    pub(super) protocol: &'a mut RunnerProtocol<L, F>,
    /// The log report.
    pub(super) log: &'a mut Log,
}

/// What the plan learned while the hooks ran.
struct Observed {
    /// The hashed graph, with the cache that stores the plan.
    graph: LoadedGraph,
    /// The cache, GitHub and fleet facts about the graph.
    observed: PlanObservations,
    /// What the recorded traces say about the missed tasks.
    traces: TraceOutcome,
}

/// A plan with its hooks running.
pub(super) struct PlanRun<'a> {
    /// The action inputs.
    inputs: &'a PlanInputs,
    /// The captured environment of the run.
    environment: &'a ProcessEnvironment,
    /// The checkout and the scratch directory.
    workspace: &'a CheckoutWorkspace,
    /// The event that started the run.
    event: EventFile,
    /// How to load the graph.
    options: LoadOptions,
    /// The config as seen through the chosen profile.
    selected: SelectedProfile<'a>,
    /// The hooks, which are already running.
    hooks: &'a PlanHooks,
    /// What the plan does with recorded traces.
    skip: TraceSkip,
}

impl<'a> PlanRun<'a> {
    /// Reads the event and picks the profile and the load options.
    pub(super) fn new(
        inputs: &'a PlanInputs,
        environment: &'a ProcessEnvironment,
        workspace: &'a CheckoutWorkspace,
        loaded: &'a LoadedConfig,
        hooks: &'a PlanHooks,
    ) -> eyre::Result<Self> {
        let event =
            EventFile::read_event_file(environment.run.event_path.as_deref());
        let run = inputs.scope.unwrap_or(loaded.config.select.run);
        let staging = workspace.temp.clone();
        let options = load_options(loaded, &event, environment, run, staging);
        Ok(Self {
            inputs,
            environment,
            workspace,
            options,
            selected: pick_profile(inputs, loaded, environment)?,
            event,
            hooks,
            skip: loaded.config.traces.skip,
        })
    }

    /// Plans beside the hooks and writes the outputs. A hook that stops the
    /// plan ends the work at once; the plan waits for the hooks only here.
    pub(super) async fn plan_and_write<L: Write, F: Write, Log: Write>(
        &self,
        out: &mut PlanOutput<'_, L, F, Log>,
    ) -> eyre::Result<()> {
        match self.hooks.race_with(self.observe()).await? {
            Hooked::Stopped { stop, answer } => {
                stop.write_outputs(out.protocol)?;
                answer.write_passed(out.protocol)
            }
            Hooked::Planned { done, answer } => {
                self.report(done, &answer, out).await
            }
        }
    }

    /// Hashes the graph while GitHub and the cache are asked, then asks the
    /// cache about the hashes.
    async fn observe(&self) -> eyre::Result<Observed> {
        let lookups =
            PlanLookups::new(
                &self.event,
                &self.selected.probes,
                self.hooks,
                self.skip,
            );
        let looking = hash_and_look_up(
            self.environment,
            self.workspace,
            &self.options,
            &lookups,
        );
        let (graph, mut github) = Box::pin(looking).await?;
        let candidates = std::mem::take(&mut github.candidates);
        let observed = github.into_observations(&graph.graph);
        let traces = PhaseTimer::time_work("matched the traces", || {
            TraceOutcome::find_matches(
                self.skip,
                &self.workspace.root,
                &graph,
                &observed.cache,
                &candidates,
            )
        });
        Ok(Observed {
            graph,
            observed,
            traces,
        })
    }

    /// Stores the traces the plan carries into this run, best effort.
    async fn carry_traces(&self, cache: &PlanCache, traces: &[Trace]) {
        if traces.is_empty() {
            return;
        }
        let guaranteed = &self.environment.guaranteed;
        let store =
            TraceStore::new(cache.clone(), guaranteed.repository.clone());
        let at = (guaranteed.run_id, guaranteed.run_attempt);
        store
            .carry_traces(at, traces.to_vec())
            .await
            .inspect_err(|error| {
                tracing::warn!("couldn't carry the traces forward: {error:#}");
            })
            .ok();
    }

    /// Plans the shards, writes the report, the outputs and the hooks'
    /// pass-through outputs, and stores the plan in the cache.
    async fn report<L: Write, F: Write, Log: Write>(
        &self,
        done: Observed,
        answer: &Arc<HookAnswer>,
        out: &mut PlanOutput<'_, L, F, Log>,
    ) -> eyre::Result<()> {
        let Observed {
            graph,
            observed,
            traces,
        } = done;
        let request = build_request(
            self.inputs,
            &self.selected,
            &self.environment.run,
            &graph,
            observed,
            traces.to_matches(),
        )?;
        let sites = TagSites::new(&self.workspace.root, &graph.packages.dirs);
        let plan = PhaseTimer::time_work("planned the shards", || {
            sites.plan_or_blame_tag(&request, self.environment)
        })?;
        let (store, cache) = self.environment.pick_plan_cache(&graph.cache)?;
        let at = PlanLocation {
            attempt: self.environment.guaranteed.run_attempt,
            step: self.environment.guaranteed.step.clone(),
            store,
        };
        let key = self.environment.build_run_key_at(&at);
        store_plan_in_cache(&cache, store, &key, &plan).await?;
        traces.log_summary(&plan);
        self.carry_traces(&cache, &traces.list_carried(&plan)).await;
        PlanReport {
            plan: &plan,
            defer_to: answer.defer_to,
            at,
            passed: &answer.passed,
        }
        .log_and_write_outputs(out.protocol, out.log)?;
        answer.write_passed(out.protocol)
    }
}
