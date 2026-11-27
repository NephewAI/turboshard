//! Runs one matrix entry in process: turbo's run for exactly the entry's tasks.

use std::collections::BTreeMap;
use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::{Run, builder::RunBuilder};
use turborepo_run_opts::ExecutionSelector;
use turborepo_signals::{ShutdownReason, SignalHandler, listeners::get_signal};
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::ContinueMode;
use turboshard_plan::{Force, MatrixEntry, TaskHash, TaskKey};

use crate::exit::{Classified, Exit};
use crate::readiness::Readiness;
use crate::turbo::cache::{Cause, FailedList, FailedRecord, RecordVersion};
use crate::turbo::graph::GraphError;
use crate::turbo::needs::Needing;
use crate::turbo::order::{BasePath, ShortestFirst};
use crate::turbo::settings::{RunSetup, TurboSettings};
use crate::turbo::summary::{FailedTask, Summaries, Summary, SummaryError};

/// What a shard run needs beyond its entry.
#[derive(Debug, Clone, Default)]
pub struct ShardOptions {
    /// Whether the plan was forced, which adds `--force`.
    pub force: ForceMode,
    /// The `TURBO_*` values turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The `PATH` exported directories go in front of.
    pub path: BasePath,
}

/// Whether turbo ignores the cache for reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ForceMode {
    /// Use the cache.
    #[default]
    Off,
    /// `--force`.
    On,
}

impl From<Force> for ForceMode {
    fn from(force: Force) -> Self {
        match force {
            Force::Off => Self::Off,
            Force::On => Self::On,
        }
    }
}

/// A task whose hash in the shard differs from the plan's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashMismatch {
    /// The task.
    pub task: TaskKey,
    /// The plan's hash.
    pub plan: TaskHash,
    /// Turbo's hash in this shard.
    pub turbo: TaskHash,
}

/// Whether the shard's hashes are the plan's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parity {
    /// Every hash the entry holds matched.
    Matched,
    /// The entry holds no hashes, so there was nothing to check.
    Skipped,
    /// The first task, by id, whose hash differs.
    Mismatch(HashMismatch),
}

/// How the shard ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShardExit {
    /// Every task passed, or was a cache hit.
    Passed,
    /// A task or a setup failed.
    TaskFailed,
    /// A signal stopped the run.
    Interrupted,
    /// The plan's hashes are not turbo's; the shard fails with exit 4.
    HashMismatch,
}

/// What a shard run found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardOutcome {
    /// How it ended.
    pub exit: ShardExit,
    /// The failed tasks, by id.
    pub failed: Vec<FailedTask>,
    /// The hash check.
    pub parity: Parity,
}

/// Why a shard could not run.
#[derive(Debug, thiserror::Error)]
pub enum ShardError {
    /// Turbo's run could not be built.
    #[error(transparent)]
    Graph(#[from] GraphError),
    /// The signal handlers could not be registered.
    #[error("couldn't listen for signals: {0}")]
    Signals(Cause),
    /// Turbo's run failed outright.
    #[error("turbo run: {0}")]
    Run(Box<turborepo_run::Error>),
    /// Turbo's summary could not be read.
    #[error(transparent)]
    Summary(#[from] SummaryError),
    /// The plan's hash is not turbo's.
    #[error(
        "hash mismatch for {task}\n   plan (shared walk): {plan}   turbo in this shard: {turbo}"
    )]
    HashMismatch {
        /// The task.
        task: TaskKey,
        /// The plan's hash, shortened.
        plan: Abbreviated,
        /// Turbo's hash, shortened.
        turbo: Abbreviated,
    },
}

text_type!(
    /// A hash cut to its first characters, for messages.
    Abbreviated
);

impl Classified for ShardError {
    fn exit(&self) -> Exit {
        match self {
            Self::Run(_) | Self::Graph(_) | Self::HashMismatch { .. } => {
                Exit::Turbo
            }
            Self::Signals(_) | Self::Summary(_) => Exit::Other,
        }
    }
}

impl From<turborepo_run::Error> for ShardError {
    fn from(error: turborepo_run::Error) -> Self {
        Self::Run(Box::new(error))
    }
}

impl ShardOutcome {
    /// The error a hash mismatch makes, which the command returns after reporting the failed tasks.
    #[must_use]
    pub fn mismatch(&self) -> Option<ShardError> {
        let Parity::Mismatch(mismatch) = &self.parity else {
            return None;
        };
        let short = |hash: &TaskHash| {
            Abbreviated::from(format!(
                "{}…",
                hash.to_string().chars().take(6).collect::<String>()
            ))
        };
        Some(ShardError::HashMismatch {
            task: mismatch.task.clone(),
            plan: short(&mismatch.plan),
            turbo: short(&mismatch.turbo),
        })
    }

    /// The failed list `put_failed` stores, one record per failed task.
    #[must_use]
    pub fn records(&self, entry: &MatrixEntry) -> FailedList {
        FailedList(
            self.failed
                .iter()
                .map(|task| FailedRecord {
                    version: RecordVersion(1),
                    task: task.task.clone(),
                    hash: task.hash.clone(),
                    shard: entry.name.clone(),
                    error: task.error.clone(),
                    exit: task.exit,
                })
                .collect(),
        )
    }
}

/// Runs matrix entries.
#[derive(Debug, Clone, Copy)]
pub struct Shard;

impl Shard {
    /// Runs the entry's tasks in one in-process turbo run and checks the hashes.
    pub async fn run(
        root: AbsoluteSystemPathBuf,
        entry: &MatrixEntry,
        readiness: Arc<dyn Readiness>,
        options: ShardOptions,
    ) -> Result<ShardOutcome, ShardError> {
        let before = Summaries::list(root.as_std_path())?;
        let signals = SignalHandler::new(get_signal().map_err(|error| {
            ShardError::Signals(Cause::from(error.to_string()))
        })?);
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
        Ok(Self::outcome(entry, exit, &summary, root.as_std_path()))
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
        setup.layer.concurrency = Some(entry.concurrency.0.to_string());
        setup.layer.run_summary = Some(true);
        setup.layer.force = (options.force == ForceMode::On).then_some(true);
        let builder = RunBuilder::new(setup.input()?, None)
            .map_err(ShardError::from)?
            .with_scheduler(scheduler.clone());
        let building = builder.build(signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        Ok(run)
    }

    /// Runs turbo, stopping every task process on a signal, as `turbo run` does.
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

    /// The outcome from turbo's exit and its summary.
    fn outcome(
        entry: &MatrixEntry,
        exit: ShardExit,
        summary: &Summary,
        root: &std::path::Path,
    ) -> ShardOutcome {
        let parity = Self::parity(entry, summary);
        let exit = if matches!(parity, Parity::Mismatch(_)) {
            ShardExit::HashMismatch
        } else {
            exit
        };
        ShardOutcome {
            exit,
            failed: summary.failed(root),
            parity,
        }
    }

    /// Checks each task's hash against the entry's; an entry without hashes skips the check.
    fn parity(entry: &MatrixEntry, summary: &Summary) -> Parity {
        let planned: BTreeMap<&TaskKey, &TaskHash> = entry
            .tasks
            .iter()
            .filter_map(|(key, task)| Some((key, task.hash.as_ref()?)))
            .collect();
        if planned.is_empty() {
            return Parity::Skipped;
        }
        let mut tasks: Vec<_> = summary.tasks.iter().collect();
        tasks.sort_by(|a, b| a.task_id.cmp(&b.task_id));
        let differing = tasks.into_iter().find_map(|task| {
            let plan = planned.get(&task.task_id)?;
            let turbo = task.hash.as_ref()?;
            (turbo != *plan).then(|| HashMismatch {
                task: task.task_id.clone(),
                plan: (*plan).clone(),
                turbo: turbo.clone(),
            })
        });
        differing.map_or(Parity::Matched, Parity::Mismatch)
    }
}

#[cfg(test)]
mod tests;
