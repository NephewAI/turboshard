//! Runs matrix entries.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::{Run, builder::RunBuilder};
use turborepo_run_opts::ExecutionSelector;
use turborepo_signals::{ShutdownReason, SignalHandler};
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::ContinueMode;
use turboshard_plan::{CacheForce, MatrixEntry};

use super::error::ShardError;
use super::exit::ShardExit;
use super::options::ShardOptions;
use super::outcome::ShardOutcome;
use super::signals::ShardSignals;
use crate::needs::NeedDerivation;
use crate::order::ShortestFirst;
use crate::readiness::CapabilityReadiness;
use crate::settings::RunSetup;
use crate::summary::SummaryPaths;

/// Runs matrix entries.
#[derive(Debug, Clone, Copy)]
pub struct ShardRunner;

impl ShardRunner {
    /// Runs the entry's tasks in one turbo run and checks the hashes.
    pub async fn run_shard_tasks(
        root: AbsoluteSystemPathBuf,
        entry: &MatrixEntry,
        readiness: Arc<dyn CapabilityReadiness>,
        options: ShardOptions,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, ShardError> {
        let before = SummaryPaths::list_summary_paths(root.as_std_path())?;
        let scheduler = Arc::new(ShortestFirst::new(
            entry,
            readiness,
            options.path.clone(),
        ));
        let building = Self::build_shard_run(
            &root, entry, &options, &scheduler, &signals.0,
        );
        let run = Box::pin(building).await?;
        scheduler.set_needs(
            &NeedDerivation::new(&run, entry, &options.tags).derive_needs(),
        );
        let exit = Box::pin(Self::execute_shard_run(&run, &signals.0)).await?;
        let summary = SummaryPaths::list_summary_paths(root.as_std_path())?
            .read_newest_since(&before)?;
        turborepo_log::flush();
        Ok(ShardOutcome::new(entry, exit, &summary))
    }

    /// Turbo's run for exactly the entry's tasks.
    async fn build_shard_run(
        root: &AbsoluteSystemPathBuf,
        entry: &MatrixEntry,
        options: &ShardOptions,
        scheduler: &Arc<ShortestFirst>,
        signals: &SignalHandler,
    ) -> Result<Run, ShardError> {
        let selector = ExecutionSelector {
            tasks: entry.tasks.iter().map(|task| task.id.to_string()).collect(),
            continue_execution: ContinueMode::DependenciesSuccessful,
            ..ExecutionSelector::default()
        };
        let mut setup =
            RunSetup::new(root.clone(), options.settings.clone(), selector);
        setup.layer.concurrency =
            Some(entry.concurrency.as_number().to_string());
        setup.layer.run_summary = Some(true);
        setup.layer.force = (options.force == CacheForce::On).then_some(true);
        let builder = RunBuilder::new(setup.builder_input()?, None)
            .map_err(ShardError::from)?
            .with_scheduler(scheduler.clone());
        let building = builder.build(signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        Ok(run)
    }

    /// Runs turbo, then reads whether a signal stopped it.
    async fn execute_shard_run(
        run: &Run,
        signals: &SignalHandler,
    ) -> Result<ShardExit, ShardError> {
        let code = run.run(None, false).await?;
        signals.close().await;
        let signalled =
            signals.shutdown_reason() == Some(ShutdownReason::Signal);
        Ok(match (code, signalled) {
            (_, true) => ShardExit::Interrupted,
            (0, false) => ShardExit::Passed,
            _ => ShardExit::TaskFailed,
        })
    }
}
