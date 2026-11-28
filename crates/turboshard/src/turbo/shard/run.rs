//! Runs matrix entries.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::{Run, builder::RunBuilder};
use turborepo_run_opts::ExecutionSelector;
use turborepo_signals::{ShutdownReason, SignalHandler, listeners::get_signal};
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::ContinueMode;
use turboshard_plan::MatrixEntry;

use super::error::ShardError;
use super::exit::ShardExit;
use super::options::{ForceMode, ShardOptions};
use super::outcome::ShardOutcome;
use crate::readiness::Readiness;
use crate::turbo::needs::Needing;
use crate::turbo::order::ShortestFirst;
use crate::turbo::settings::RunSetup;
use crate::turbo::summary::Summaries;

/// Runs matrix entries.
#[derive(Debug, Clone, Copy)]
pub struct Shard;

impl Shard {
    /// Runs the entry's tasks in one turbo run and checks the hashes.
    pub async fn run(
        root: AbsoluteSystemPathBuf,
        entry: &MatrixEntry,
        readiness: Arc<dyn Readiness>,
        options: ShardOptions,
    ) -> Result<ShardOutcome, ShardError> {
        let before = Summaries::list(root.as_std_path())?;
        let signals =
            SignalHandler::new(get_signal().map_err(ShardError::signals)?);
        let scheduler = Arc::new(ShortestFirst::new(
            entry,
            readiness,
            options.path.clone(),
        ));
        let building =
            Self::build(&root, entry, &options, &scheduler, &signals);
        let run = Box::pin(building).await?;
        scheduler.set_needs(&Needing::new(&run, entry).derive());
        let exit = Box::pin(Self::execute(&run, &signals)).await?;
        let summary =
            Summaries::list(root.as_std_path())?.newest_since(&before)?;
        turborepo_log::flush();
        let root = root.as_std_path();
        Ok(ShardOutcome::new(entry, exit, &summary, root))
    }

    /// Turbo's run for exactly the entry's tasks.
    async fn build(
        root: &AbsoluteSystemPathBuf,
        entry: &MatrixEntry,
        options: &ShardOptions,
        scheduler: &Arc<ShortestFirst>,
        signals: &SignalHandler,
    ) -> Result<Run, ShardError> {
        let selector = ExecutionSelector {
            tasks: entry.tasks.keys().map(ToString::to_string).collect(),
            continue_execution: ContinueMode::DependenciesSuccessful,
            ..ExecutionSelector::default()
        };
        let mut setup =
            RunSetup::new(root.clone(), options.settings.clone(), selector);
        setup.layer.concurrency =
            Some(entry.concurrency.as_number().to_string());
        setup.layer.run_summary = Some(true);
        setup.layer.force = (options.force == ForceMode::On).then_some(true);
        let builder = RunBuilder::new(setup.input()?, None)
            .map_err(ShardError::from)?
            .with_scheduler(scheduler.clone());
        let building = builder.build(signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        Ok(run)
    }

    /// Runs turbo, stopping every task process on a signal.
    async fn execute(
        run: &Run,
        signals: &SignalHandler,
    ) -> Result<ShardExit, ShardError> {
        let running = run.run(None, false);
        tokio::pin!(running);
        let (result, interrupted) = tokio::select! {
            biased;
            () = signals.signal_started() => {
                let result = (&mut running).await;
                signals.done().await;
                (result, true)
            }
            result = &mut running => {
                signals.close().await;
                (result, false)
            }
        };
        let code = result?;
        let signalled = interrupted
            || signals.shutdown_reason() == Some(ShutdownReason::Signal);
        Ok(match (code, signalled) {
            (_, true) => ShardExit::Interrupted,
            (0, false) => ShardExit::Passed,
            _ => ShardExit::TaskFailed,
        })
    }
}
