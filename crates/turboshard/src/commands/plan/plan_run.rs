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
use crate::commands::{CheckoutWorkspace, PlanInputs};
use crate::environment::ProcessEnvironment;
use turboshard_config::{LoadedConfig, SelectedProfile};
use turboshard_plan::ShardPlan;
use turboshard_plan::TraceSkip;
use turboshard_setups::protocol::RunnerProtocol;
use turboshard_turbo::{LoadOptions, LoadedGraph};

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
    facts: PlanObservations,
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
        let lookups = self.build_lookups();
        let looking = hash_and_look_up(
            self.environment,
            self.workspace,
            &self.options,
            &lookups,
        );
        let (graph, mut github) = Box::pin(looking).await?;
        let candidates = std::mem::take(&mut github.candidates);
        let mut facts = github.into_observations(&graph.graph);
        let traces = PhaseTimer::time_work("matched the traces", || {
            TraceOutcome::find_matches(
                self.skip,
                &self.workspace.root,
                &graph,
                &facts.cache,
                &candidates,
            )
        });
        facts.traces = traces.to_matches();
        Ok(Observed {
            graph,
            facts,
            traces,
        })
    }

    /// Gathers the questions the plan asks GitHub and the cache.
    fn build_lookups(&self) -> PlanLookups<'_> {
        PlanLookups::new(
            &self.event,
            &self.selected.probes,
            self.hooks,
            self.skip,
        )
    }

    /// Plans the shards of the observed tasks.
    fn plan_tasks(
        &self,
        graph: &LoadedGraph,
        facts: PlanObservations,
    ) -> eyre::Result<ShardPlan> {
        let request = build_request(
            self.inputs,
            &self.selected,
            &self.environment.run,
            graph,
            facts,
        )?;
        let sites = TagSites::new(&self.workspace.root, &graph.packages.dirs);
        PhaseTimer::time_work("planned the shards", || {
            sites.plan_or_blame_tag(&request, self.environment)
        })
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
            facts,
            traces,
        } = done;
        let plan = self.plan_tasks(&graph, facts)?;
        let (store, cache) = self.environment.pick_plan_cache(&graph.cache)?;
        let at = self.environment.build_plan_location(store);
        let key = self.environment.build_run_key_at(&at);
        store_plan_in_cache(&cache, store, &key, &plan).await?;
        traces
            .report_and_carry(&plan, &cache, self.environment)
            .await;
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
