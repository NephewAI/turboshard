//! The steps after the tasks ran: the report, the optional cancel and the exit
//! verdict.

use std::io::Write;

use eyre::WrapErr as _;

use super::ShardReport;
use super::run::ShardRun;
use super::settlement::ShardSettlement;
use crate::commands::run::RunLog;
use crate::commands::run::cancellation::cancel_listed_run;
use turboshard_setups::{RunningSetups, SetupTiming, StepOutput};
use turboshard_turbo::{ShardExit, ShardOutcome};

impl ShardRun<'_> {
    /// Reports to the runner, cancels the run if the config asks and no failed
    /// task did already, and judges the outcome.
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
        let setup = usize::from(settled.setup.is_some());
        let failures = outcome.failed.len().saturating_add(setup);
        let cancelling = if failures > 0 && !self.cancellation.has_attempted() {
            cancel_listed_run(self.environment, &self.cancel_on).await
        } else {
            None
        };
        log.write_finished_line(failures, cancelling.as_deref());
        Self::judge_outcome(outcome, failures)
    }

    /// Writes the shard report to the runner's files.
    fn publish_report(
        &self,
        outcome: &ShardOutcome,
        settled: &ShardSettlement,
        timings: &[SetupTiming],
        outputs: &[StepOutput],
    ) -> eyre::Result<()> {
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

    /// Turns a hash mismatch into an error and any other failure into a
    /// "the shard failed" error, which makes the action exit with 1.
    fn judge_outcome(
        outcome: &ShardOutcome,
        failures: usize,
    ) -> eyre::Result<()> {
        outcome
            .mismatch_error()
            .map_or(Ok(()), |error| Err(eyre::Report::from(error)))?;
        let passed = failures == 0 && outcome.exit == ShardExit::Passed;
        passed
            .then_some(())
            .ok_or_else(|| eyre::Report::msg("the shard failed"))
    }
}
