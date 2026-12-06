//! What follows the shard: report, failed list, cancel and exit.

use std::io::Write;

use eyre::WrapErr as _;

use super::run_cancellation::RunCancellation;
use super::shard_settlement::ShardSettlement;
use super::shard_run::ShardRun;
use super::{FailedStore, RunError, RunLog, ShardReport};
use turboshard_setups::{RunningSetups, SetupTiming, StepOutput};
use turboshard_turbo::shard::{ShardExit, ShardOutcome};

impl ShardRun<'_> {
    /// Reports, stores the failed list, cancels if asked, and judges it.
    pub(super) async fn finish_shard<W: Write>(
        &self,
        outcome: &ShardOutcome,
        settled: &ShardSettlement,
        setups: &RunningSetups,
        log: &mut RunLog<W>,
    ) -> eyre::Result<()> {
        log.write_failed_lines(&outcome.failed);
        let timings = setups.setup_timings().await;
        let outputs = setups.step_outputs().await;
        self.publish_report(outcome, settled, &timings, &outputs)
            .wrap_err("couldn't report to the runner")?;
        self.store_failed(outcome)
            .await
            .wrap_err("couldn't store the failed tasks")?;
        let setup = usize::from(settled.setup.is_some());
        let failures = outcome.failed.len().saturating_add(setup);
        let cancel = RunCancellation::from_listed_event(
            self.environment,
            &self.cancel_on,
        );
        let cancelling = match cancel {
            Some(cancel) if failures > 0 => cancel.cancel_and_describe().await,
            _ => None,
        };
        log.write_finished_line(failures, cancelling.as_deref());
        Self::judge_outcome(outcome, failures)
    }

    /// Writes the report to the runner's files.
    fn publish_report(
        &self,
        outcome: &ShardOutcome,
        settled: &ShardSettlement,
        timings: &[SetupTiming],
        outputs: &[StepOutput],
    ) -> Result<(), RunError> {
        let report = ShardReport {
            shard: &self.shard_entry().name,
            failed: &outcome.failed,
            setup: settled.setup.as_ref(),
            timings,
            outputs,
        };
        let mut live = self.environment.files.open_protocol()?;
        Ok(report.write_failure_report(&mut live)?)
    }

    /// Stores the failed list in the remote cache, where the gate reads it.
    async fn store_failed(
        &self,
        outcome: &ShardOutcome,
    ) -> Result<(), RunError> {
        let entry = self.shard_entry();
        let store = FailedStore {
            environment: self.environment,
            workspace: &self.workspace,
            entry,
        };
        store.save_failed_list(&outcome.failed_records(entry)).await
    }

    /// A hash mismatch or any failure is an error.
    fn judge_outcome(
        outcome: &ShardOutcome,
        failures: usize,
    ) -> eyre::Result<()> {
        if let Some(mismatch) = outcome.mismatch_error() {
            return Err(mismatch.into());
        }
        let passed = failures == 0 && outcome.exit == ShardExit::Passed;
        passed.then_some(()).ok_or(RunError::ShardFailed.into())
    }
}
