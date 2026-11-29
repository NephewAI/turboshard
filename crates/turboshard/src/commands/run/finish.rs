//! What follows the shard: report, failed list, cancel and exit.

use std::io::{self, Write};

use eyre::WrapErr as _;

use super::cancel::Cancel;
use super::settled::Settled;
use super::shard_run::ShardRun;
use super::{FailedStore, RunError, RunLog, ShardReport};
use turboshard_setups::SetupTiming;
use turboshard_setups::protocol::Protocol;
use turboshard_turbo::shard::{ShardExit, ShardOutcome};

impl ShardRun<'_> {
    /// Reports, stores the failed list, cancels if asked, and judges it.
    pub(super) async fn finish_shard<W: Write>(
        &self,
        outcome: &ShardOutcome,
        settled: &Settled,
        timings: &[SetupTiming],
        log: &mut RunLog<W>,
    ) -> eyre::Result<()> {
        log.failed(&outcome.failed);
        self.publish_report(outcome, settled, timings)
            .wrap_err("couldn't report to the runner")?;
        self.store_failed(outcome)
            .await
            .wrap_err("couldn't store the failed tasks")?;
        let setup = usize::from(settled.setup.is_some());
        let failures = outcome.failed.len().saturating_add(setup);
        let cancel = Cancel::of(self.environment, &self.cancel_on);
        let cancelling = match cancel {
            Some(cancel) if failures > 0 => cancel.send().await,
            _ => None,
        };
        log.finished(failures, cancelling.as_deref());
        Self::judge_outcome(outcome, failures)
    }

    /// Writes the report to the runner's files, or nowhere outside Actions.
    fn publish_report(
        &self,
        outcome: &ShardOutcome,
        settled: &Settled,
        timings: &[SetupTiming],
    ) -> Result<(), RunError> {
        let report = ShardReport {
            shard: &self.shard_entry().name,
            failed: &outcome.failed,
            setup: settled.setup.as_ref(),
            timings,
        };
        if self.environment.on_github() {
            let mut live = self.environment.files.open_protocol()?;
            return Ok(report.publish(&mut live)?);
        }
        let mut quiet =
            Protocol::new(io::sink(), io::sink(), io::sink(), io::sink());
        Ok(report.publish(&mut quiet)?)
    }

    /// Stores the failed list where the gate or a developer reads it.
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
        store.save(&outcome.failed_records(entry)).await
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
