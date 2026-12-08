//! Test code that runs the plans and shards of a case.

use std::fs;
use std::sync::Arc;

use turboshard_plan::MatrixEntry;
use turboshard_turbo::AbsoluteSystemPathBuf;

use super::PlanCase;
use super::PlanOutcome;
use super::PlanSetup;
use super::no_setups::NoSetups;
use super::{Attempt, Failure, PlanFailure, capture_annotations};
use crate::commands::commands_tests::command_cases::git::clone_repository;
use crate::commands::commands_tests::command_cases::mock::run_case_on_runtime;
use crate::commands::{ChosenCommand, PlanInputs};
use turboshard_setups::protocol::{EntryFile, NameComparison, RunnerProtocol};

use turboshard_turbo::TurboSettings;
use turboshard_turbo::{ShardExit, ShardOptions, ShardSignals, ShardTurboRun};

impl PlanCase {
    /// Plans with `setup` and reads what it wrote.
    pub(crate) fn plan_with(
        &self,
        setup: &PlanSetup,
    ) -> Result<PlanOutcome, Failure> {
        self.attempt_plan(setup)?
            .map_err(|error| Failure::msg(format!("{error:?}")))
    }

    /// Plans with `setup`, returning the plan's own failure inside and the
    /// harness's failure outside.
    pub(crate) fn attempt_plan(
        &self,
        setup: &PlanSetup,
    ) -> Attempt<PlanOutcome> {
        let environment = self.build_environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse_into()?;
        let mut protocol =
            RunnerProtocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut log = Vec::new();
        let (planned, annotations) = capture_annotations(|| {
            let planned =
                inputs.run_plan(&environment, &mut protocol, &mut log);
            run_case_on_runtime(planned)
        });
        let planned = planned?;
        let read = |()| -> Result<PlanOutcome, Failure> {
            let parts = protocol;
            let written = String::from_utf8_lossy(&parts.outputs);
            let outputs = written
                .parse::<EntryFile>()?
                .latest_values(NameComparison::IgnoreCase);
            Ok(PlanOutcome {
                outputs,
                summary: String::from_utf8_lossy(&parts.summary).into_owned(),
                log: String::from_utf8_lossy(&log).into_owned(),
                file: self.read_stored_plan(setup.run)?,
            })
        };
        planned.map_or_else(
            |report| Ok(Err(PlanFailure::new(report, annotations))),
            |()| read(()).map(Ok),
        )
    }

    /// Plans through the command itself, writing into the runner's files.
    pub(crate) fn through_the_runners_files(
        &self,
        setup: &PlanSetup,
    ) -> Result<String, Failure> {
        let environment = self.build_environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse_into()?;
        run_case_on_runtime(
            ChosenCommand::Plan(inputs).run_command(&environment),
        )?
        .map_err(|failure| Failure::msg(format!("{failure:?}")))?;
        Ok(fs::read_to_string(self.dir.path().join("output"))?)
    }

    /// Runs every entry in its own clone of the checkout, and each run must
    /// pass.
    pub(crate) fn run_shards(
        &self,
        entries: &[MatrixEntry],
    ) -> Result<(), Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        let settings: TurboSettings =
            self.mock_case().turbo_team_values().into_iter().collect();
        for entry in entries {
            let clone = tempfile::tempdir()?;
            let target = clone.path().join("clone");
            clone_repository(&self.checkout_root(), &target)?;
            let root = AbsoluteSystemPathBuf::try_from(target.as_path())?;
            let options = ShardOptions {
                settings: settings.clone(),
                ..ShardOptions::default()
            };
            let signals = runtime
                .block_on(async { ShardSignals::listen_for_signals() })?;
            let ran =
                ShardTurboRun::new(root, entry, Arc::new(NoSetups), options)
                    .execute_tasks(&signals);
            let ran = runtime.block_on(Box::pin(ran))?;
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
        Ok(())
    }
}
