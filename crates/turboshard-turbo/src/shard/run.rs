//! Builds and executes the single turbo run that covers one matrix entry's
//! tasks.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::{Run, builder::RunBuilder};
use turborepo_run_opts::ExecutionSelector;
use turborepo_signals::{ShutdownReason, SignalHandler};
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::ContinueMode;
use turboshard_plan::{CacheForce, MatrixEntry};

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

/// # Shard Turbo Run
///
/// One matrix entry, run as a single turbo run of exactly its tasks.
#[derive(Debug)]
pub struct ShardTurboRun<'a> {
    /// The repository root.
    root: AbsoluteSystemPathBuf,
    /// The matrix entry to run.
    entry: &'a MatrixEntry,
    /// The options that the run needs beyond its entry.
    options: ShardOptions,
    /// The scheduler that orders and gates the entry's tasks.
    scheduler: Arc<ShardScheduler>,
}

impl<'a> ShardTurboRun<'a> {
    /// # New Shard Run
    ///
    /// Creates a run of `entry` in the repository at `root`, with each task
    /// waiting on `readiness`.
    pub fn new(
        root: AbsoluteSystemPathBuf,
        entry: &'a MatrixEntry,
        readiness: Arc<dyn CapabilityReadiness>,
        options: ShardOptions,
    ) -> Self {
        let scheduler = Arc::new(ShardScheduler::new(
            entry,
            readiness,
            options.inherited_path.clone(),
        ));
        Self {
            root,
            entry,
            options,
            scheduler,
        }
    }

    /// # Execute Shard Tasks
    ///
    /// Runs the entry's tasks in one turbo run, reads back turbo's run summary,
    /// and checks the task hashes against the plan.
    pub async fn execute_tasks(
        self,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, TurboError> {
        let before = SummaryPaths::list_summary_paths(self.root.as_std_path())?;
        let run = Box::pin(self.build_turbo_run(&signals.0)).await?;
        let rules = &self.options.tag_rules;
        self.scheduler.set_needs(
            &NeedDerivation::new(&run, self.entry, rules).derive_needs(),
        );
        let exit = Box::pin(run_turbo_to_exit(&run, &signals.0)).await?;
        let summary =
            SummaryPaths::list_summary_paths(self.root.as_std_path())?
                .read_newest_since(&before)?;
        turborepo_log::flush();
        Ok(ShardOutcome::new(self.entry, exit, &summary))
    }

    /// Builds turbo's run for exactly the entry's tasks, with the entry's
    /// concurrency and run summaries on.
    async fn build_turbo_run(
        &self,
        signals: &SignalHandler,
    ) -> Result<Run, TurboError> {
        let selector = ExecutionSelector {
            tasks: self
                .entry
                .tasks
                .iter()
                .map(|task| task.id.to_string())
                .collect(),
            continue_execution: ContinueMode::DependenciesSuccessful,
            ..ExecutionSelector::default()
        };
        let mut setup = RunSetup::new(
            self.root.clone(),
            self.options.settings.clone(),
            selector,
        );
        let concurrency = u8::from(self.entry.concurrency).to_string();
        setup.layer.concurrency = Some(concurrency);
        setup.layer.run_summary = Some(true);
        setup.layer.force =
            (self.options.force == CacheForce::On).then_some(true);
        let builder = RunBuilder::new(setup.builder_input()?, None)
            .map_err(TurboError::from)?
            .with_scheduler(self.scheduler.clone());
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
