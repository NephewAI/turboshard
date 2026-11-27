//! What follows the shard: report, failed list, cancel and exit.

use std::io::{self, Write};
use std::process::ExitCode;

use super::cancel::Cancel;
use super::prepared::Prepared;
use super::settled::Settled;
use super::{FailedStore, Failures, RunError, RunLog, ShardReport};
use crate::actions::protocol::Protocol;
use crate::actions::setups::Timing;
use crate::exit::{Context, Exit, Failure};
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
    /// Reports, stores the failed list, cancels if asked, picks the exit.
    pub(super) async fn run<W: Write>(
        &self,
        log: &mut RunLog<W>,
    ) -> Result<ExitCode, Failure> {
        let (prepared, outcome) = (self.prepared, self.outcome);
        log.failed(&outcome.failed);
        self.publish().context("couldn't report to the runner")?;
        self.keep()
            .await
            .context("couldn't store the failed tasks")?;
        let setup = self.settled.setup.as_ref();
        let failures = Failures::of(outcome, setup);
        let cancel = Cancel::of(prepared.environment, &prepared.cancel_on);
        let cancelling = match cancel {
            Some(cancel) if failures.0 > 0 => cancel.send().await,
            _ => None,
        };
        log.finished(failures, cancelling.as_ref());
        self.exit(failures)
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

    /// 4 for a hash mismatch, 1 for any failure, else 0.
    fn exit(&self, failures: Failures) -> Result<ExitCode, Failure> {
        if let Some(mismatch) = self.outcome.mismatch() {
            return Err(mismatch.into());
        }
        let passed = failures.0 == 0 && self.outcome.exit == ShardExit::Passed;
        let exit = if passed {
            Exit::Success
        } else {
            Exit::TaskFailed
        };
        Ok(exit.code())
    }
}
