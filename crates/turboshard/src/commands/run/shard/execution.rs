//! The method that starts a shard's setups, runs its tasks in process and
//! finishes the setups.

use std::io;
use std::sync::Arc;
use tokio::sync::mpsc;
use turboshard_turbo::TurboError;

use eyre::WrapErr as _;
use turboshard_plan::{EnvVar, Rendered};

use super::run::ShardRun;
use super::settlement::ShardSettlement;
use crate::commands::run::RunLog;
use crate::commands::run::setup_gate::SetupGate;
use turboshard_setups::RunningSetups;
use turboshard_turbo::{
    RecordedTrace, ShardOptions, ShardOutcome, ShardSignals, ShardTracing,
    ShardTurboRun, TraceSettings,
};

/// The name of the environment variable that gives every task the shard's name.
const SHARD_VARIABLE: &str = "TURBOSHARD_SHARD";

impl ShardRun<'_> {
    /// Listens for signals, starts the setups, runs the shard's tasks, finishes
    /// the setups, then reports the outcome. The signal handler comes first, so
    /// the setups and tasks start with the default signal dispositions.
    pub(in crate::commands) async fn execute_shard(&self) -> eyre::Result<()> {
        let mut log = RunLog::new(io::stdout(), self.cancellation.start_time());
        log.write_header(self.shard_entry());
        let signals = ShardSignals::listen_for_signals()?;
        let on = self.needed_setups();
        let provided = self.provided_setups();
        let contexts = self
            .make_contexts()
            .wrap_err("couldn't make the setups' contexts")?;
        let holds = &self.shard_entry().holds;
        let setups = RunningSetups::start_needed(
            &self.plan, &on, &provided, holds, contexts,
        );
        log.add_started_lines(&on);
        let (finished, mut arriving) = mpsc::unbounded_channel();
        let ran = self.run_tasks(&setups, &signals, finished).await;
        setups.close_waiting_holds();
        let mut traces = Vec::new();
        while let Some(recorded) = arriving.recv().await {
            traces.push(recorded);
        }
        self.store_traces(&traces).await;
        let settled = ShardSettlement::settle_shard(&ran, &setups, &on).await;
        let posts = setups.finish_posts(settled.status).await;
        let timings = setups.setup_timings().await;
        log.add_ready_lines(&timings);
        log.add_post_lines(&posts);
        let outcome = ran.wrap_err("couldn't run the shard")?;
        self.finish_shard(&outcome, &settled, &setups, &mut log)
            .await
    }

    /// Gives what the run traces when this run is one of the sampled ones, so
    /// that every shard of a sampled run records together; `None` otherwise.
    fn trace_settings(&self) -> Option<TraceSettings> {
        let run = &self.environment.guaranteed;
        self.traces.is_recording(run.run_id).then(|| TraceSettings {
            tasks: self.traces.tasks.clone(),
            run: run.run_id,
            attempt: run.run_attempt,
            shard: self.shard_entry().name.clone(),
            shim: self.environment.trace_shim(),
            scratch: self.workspace.temp.clone(),
            tool_cache: self.environment.runner.tool_cache.clone(),
        })
    }

    /// Stores the traces the shard recorded in the cache that holds the run's
    /// plan. Storing is best effort: a cache that fails is logged, and the
    /// shard's verdict does not change.
    async fn store_traces(&self, traces: &[RecordedTrace]) {
        if traces.is_empty() {
            return;
        }
        let store = self.inputs.shard.0.plan.store;
        let staging = self.workspace.temp.clone();
        self.environment
            .store_traces(
                store,
                staging,
                &self.shard_entry().name,
                traces,
            )
            .await;
    }

    /// Runs the matrix entry's tasks in process, with the shard name in every
    /// task's environment.
    async fn run_tasks(
        &self,
        setups: &RunningSetups,
        signals: &ShardSignals,
        finished: mpsc::UnboundedSender<RecordedTrace>,
    ) -> Result<ShardOutcome, TurboError> {
        let mut entry = self.shard_entry().clone();
        let name = Rendered::from(entry.name.to_string());
        entry.env.insert(EnvVar::from(SHARD_VARIABLE), name);
        let environment = self.environment;
        let force = self.inputs.force.unwrap_or_default();
        let options = ShardOptions {
            force,
            settings: environment.turbo_settings(),
            environment: environment.base_env().0,
            before_tasks: self.before_tasks(),
            batch_rules: self.batch_rules.clone(),
            scratch_dir: self.workspace.temp.clone(),
            failure_listener: self
                .cancellation
                .listen_when_listed(&self.cancel_on),
            tracing: self
                .trace_settings()
                .map(|settings| ShardTracing { settings, finished }),
        };
        let root = self.workspace.turbo_root.clone();
        ShardTurboRun::new(
            root,
            &entry,
            Arc::new(SetupGate(setups.clone())),
            options,
        )
        .execute_tasks(signals)
        .await
    }
}
