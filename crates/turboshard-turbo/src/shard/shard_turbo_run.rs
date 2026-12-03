//! One matrix entry's turbo run.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::{Run, builder::RunBuilder};
use turborepo_run_opts::ExecutionSelector;
use turborepo_signals::{ShutdownReason, SignalHandler};
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::ContinueMode;
use turboshard_plan::{CacheForce, MatrixEntry};

use super::shard_error::ShardError;
use super::shard_exit::ShardExit;
use super::shard_options::ShardOptions;
use super::shard_outcome::ShardOutcome;
use super::shard_signals::ShardSignals;
use crate::need_derivation::NeedDerivation;
use crate::readiness::CapabilityReadiness;
use crate::scheduler::ShardScheduler;
use crate::settings::RunSetup;
use crate::summary::SummaryPaths;

/// One matrix entry, run as a single turbo run of exactly its tasks.
#[derive(Debug)]
pub struct ShardTurboRun<'a> {
    /// The repository.
    root: AbsoluteSystemPathBuf,
    /// The entry to run.
    entry: &'a MatrixEntry,
    /// What the run needs beyond its entry.
    options: ShardOptions,
    /// Orders and gates the entry's tasks.
    scheduler: Arc<ShardScheduler>,
}

impl<'a> ShardTurboRun<'a> {
    /// A run of `entry` in `root`, each task waiting on `readiness`.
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

    /// Runs the entry's tasks in one turbo run and checks the hashes.
    pub async fn execute_tasks(
        self,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, ShardError> {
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

    /// Turbo's run for exactly the entry's tasks.
    async fn build_turbo_run(
        &self,
        signals: &SignalHandler,
    ) -> Result<Run, ShardError> {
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
            .map_err(ShardError::from)?
            .with_scheduler(self.scheduler.clone());
        let building = builder.build(signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        Ok(run)
    }
}

/// Runs turbo, then reads whether a signal stopped it.
async fn run_turbo_to_exit(
    run: &Run,
    signals: &SignalHandler,
) -> Result<ShardExit, ShardError> {
    let code = run.run(None, false).await?;
    signals.close().await;
    let signalled = signals.shutdown_reason() == Some(ShutdownReason::Signal);
    Ok(match (code, signalled) {
        (_, true) => ShardExit::Interrupted,
        (0, false) => ShardExit::Passed,
        _ => ShardExit::TaskFailed,
    })
}
