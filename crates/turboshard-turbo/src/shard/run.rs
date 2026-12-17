//! Builds and executes the single turbo run that covers one matrix entry's
//! tasks.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::{Run, builder::RunBuilder};
use turborepo_signals::{ShutdownReason, SignalHandler};
use turborepo_telemetry::events::command::CommandEventBuilder;
use turboshard_plan::{EnvVar, MatrixEntry};

mod batching;

use super::options::ShardOptions;
use super::outcome::ShardExit;
use super::outcome::ShardOutcome;
use super::signals::ShardSignals;
use crate::TurboError;
use crate::scheduler::CapabilityReadiness;
use crate::scheduler::NeedDerivation;
use crate::scheduler::ShardScheduler;
use crate::settings::RunSetup;
use crate::shard::SummaryPaths;
use crate::trace::TraceRecorder;

/// # Shard Turbo Run
///
/// One matrix entry, run as a single turbo run of exactly its tasks.
#[derive(derive_more::Debug)]
pub struct ShardTurboRun<'a> {
    /// The repository root.
    root: AbsoluteSystemPathBuf,
    /// The matrix entry to run.
    entry: &'a MatrixEntry,
    /// The options that the run needs beyond its entry.
    options: ShardOptions,
    /// What each task waits on, and what the `before-tasks` setups wait on.
    #[debug(skip)]
    readiness: Arc<dyn CapabilityReadiness>,
}

impl<'a> ShardTurboRun<'a> {
    /// # New Shard Run
    ///
    /// Creates a run of `entry` in the repository at `root`, with each task
    /// waiting on `readiness`, and turbo's own run waiting on it for the
    /// options' `before_tasks`.
    pub fn new(
        root: AbsoluteSystemPathBuf,
        entry: &'a MatrixEntry,
        readiness: Arc<dyn CapabilityReadiness>,
        options: ShardOptions,
    ) -> Self {
        Self {
            root,
            entry,
            options,
            readiness,
        }
    }

    /// # Execute Shard Tasks
    ///
    /// Waits for the `before-tasks` setups, runs the entry's tasks in one turbo
    /// run, reads back turbo's run summary, and checks the task hashes against
    /// the plan. When a `before-tasks` setup fails, turbo never starts and the
    /// outcome lists no failed task; the caller reports the failed setup.
    pub async fn execute_tasks(
        self,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, TurboError> {
        let waiting = self
            .readiness
            .wait_for_capabilities(&self.options.before_tasks);
        match waiting.await {
            Ok(exports) => {
                let scheduler = ShardScheduler::new(
                    self.entry,
                    self.readiness.clone(),
                    self.options
                        .environment
                        .get(&EnvVar::from("PATH"))
                        .cloned(),
                )
                .with_before_exports(exports)
                .with_failure_listener(self.options.failure_listener.clone())
                .with_trace_recorder(self.open_trace_recorder());
                self.run_with_scheduler(Arc::new(scheduler), signals).await
            }
            Err(_) => Ok(ShardOutcome::from_unstarted_run()),
        }
    }

    /// Runs turbo with `scheduler`, then reads its summary.
    async fn run_with_scheduler(
        &self,
        scheduler: Arc<ShardScheduler>,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, TurboError> {
        let before = SummaryPaths::list_summary_paths(self.root.as_std_path())?;
        let run =
            Box::pin(self.build_turbo_run(&scheduler, &signals.0)).await?;
        scheduler
            .set_needs(&NeedDerivation::new(&run, self.entry).derive_needs());
        self.open_batching(&run)
            .into_iter()
            .for_each(|broker| scheduler.set_batching(broker));
        let exit = Box::pin(run_turbo_to_exit(&run, &signals.0)).await?;
        let summary =
            SummaryPaths::list_summary_paths(self.root.as_std_path())?
                .read_newest_since(&before)?;
        turborepo_log::flush();
        let traces = scheduler
            .collect_traces()
            .into_iter()
            .map(|recorded| summary.complete_trace(recorded))
            .collect();
        Ok(ShardOutcome::new(self.entry, exit, &summary, traces))
    }

    /// Starts the recorder the options ask for. When it cannot start, the run
    /// goes on untraced and says why once.
    fn open_trace_recorder(&self) -> Option<Arc<TraceRecorder>> {
        self.options.tracing.clone().and_then(|settings| {
            TraceRecorder::open_recorder(self.root.as_std_path(), settings)
                .inspect_err(|error| tracing::warn!("{error}"))
                .ok()
        })
    }

    /// Builds turbo's run for exactly the entry's tasks, with the entry's
    /// concurrency and run summaries on.
    async fn build_turbo_run(
        &self,
        scheduler: &Arc<ShardScheduler>,
        signals: &SignalHandler,
    ) -> Result<Run, TurboError> {
        let setup =
            RunSetup::for_shard(self.root.clone(), self.entry, &self.options);
        let builder = RunBuilder::new(setup.builder_input()?, None)
            .map_err(TurboError::from)?
            .with_scheduler(scheduler.clone())
            .with_environment(
                self.options
                    .extend_environment(scheduler.render_run_environment()),
            );
        let building = builder.build(signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        Ok(run)
    }
}

/// Runs turbo to completion, then reads whether a signal stopped it.
async fn run_turbo_to_exit(
    run: &Run,
    signals: &SignalHandler,
) -> Result<ShardExit, TurboError> {
    let code = run.run(None, false).await?;
    signals.close().await;
    let signalled = signals.shutdown_reason() == Some(ShutdownReason::Signal);
    Ok(match (code, signalled) {
        (_, true) => ShardExit::Interrupted,
        (0, false) => ShardExit::Passed,
        _ => ShardExit::TaskFailed,
    })
}
