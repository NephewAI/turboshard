//! What follows the shard: report, failed list, cancel and exit.

use std::io::{self, Write};

use eyre::WrapErr as _;

use super::cancel::Cancel;
use super::prepared::Prepared;
use super::settled::Settled;
use super::{FailedStore, Failures, RunError, RunLog, ShardReport};
use crate::actions::protocol::Protocol;
use crate::actions::setups::Timing;
use crate::turbo::shard::{ShardExit, ShardOutcome};

/// A shard that has run, and what it found.
pub(super) struct Finish<'a> {
    /// The shard.
    pub(super) prepared: &'a Prepared<'a>,
    /// What its tasks did.
    pub(super) outcome: &'a ShardOutcome,
    /// How its setups ended.
    pub(super) settled: &'a Settled,
    /// When each setup started and was ready.
    pub(super) timings: &'a [Timing],
}

impl Finish<'_> {
    /// Reports, stores the failed list, cancels if asked, and judges it.
    pub(super) async fn run<W: Write>(
        &self,
        log: &mut RunLog<W>,
    ) -> eyre::Result<()> {
        let (prepared, outcome) = (self.prepared, self.outcome);
        log.failed(&outcome.failed);
        self.publish().wrap_err("couldn't report to the runner")?;
        self.keep()
            .await
            .wrap_err("couldn't store the failed tasks")?;
        let setup = self.settled.setup.as_ref();
        let failures = Failures::of(outcome, setup);
        let cancel = Cancel::of(prepared.environment, &prepared.cancel_on);
        let cancelling = match cancel {
            Some(cancel) if failures.0 > 0 => cancel.send().await,
            _ => None,
        };
        log.finished(failures, cancelling.as_ref());
        self.verdict(failures)
    }

    /// Writes the report to the runner's files, or nowhere outside Actions.
    fn publish(&self) -> Result<(), RunError> {
        let prepared = self.prepared;
        let report = ShardReport {
            shard: &prepared.entry().name,
            failed: &self.outcome.failed,
            setup: self.settled.setup.as_ref(),
            timings: self.timings,
        };
        if prepared.environment.run.on_github() {
            let mut live = Protocol::live(&prepared.environment.files)?;
            return Ok(report.publish(&mut live)?);
        }
        let mut quiet =
            Protocol::new(io::sink(), io::sink(), io::sink(), io::sink());
        Ok(report.publish(&mut quiet)?)
    }

    /// Stores the failed list where the gate or a developer reads it.
    async fn keep(&self) -> Result<(), RunError> {
        let prepared = self.prepared;
        let store = FailedStore {
            environment: prepared.environment,
            workspace: &prepared.workspace,
            entry: prepared.entry(),
        };
        store.save(&self.outcome.records(prepared.entry())).await
    }

    /// A hash mismatch or any failure is an error.
    fn verdict(&self, failures: Failures) -> eyre::Result<()> {
        if let Some(mismatch) = self.outcome.mismatch() {
            return Err(mismatch.into());
        }
        let passed = failures.0 == 0 && self.outcome.exit == ShardExit::Passed;
        passed.then_some(()).ok_or(RunError::ShardFailed.into())
    }
}
