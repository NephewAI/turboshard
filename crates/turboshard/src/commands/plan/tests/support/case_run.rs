//! Plans and shards a case runs.

use std::fs;
use std::sync::Arc;

use serde_json::Value;
use turboshard_plan::MatrixEntry;
use turboshard_turbo::AbsoluteSystemPathBuf;

use super::Case;
use super::Outcome;
use super::Setup;
use super::no_setups::NoSetups;
use super::{Attempt, Failure};
use crate::commands::tests::support::git::GitRunner;
use crate::commands::tests::support::mock::RuntimeBlock;
use crate::commands::{PlanCommand, PlanInputs};
use turboshard_setups::protocol::{EntryFile, EntryKeys, RunnerProtocol};

use turboshard_turbo::TurboSettings;
use turboshard_turbo::shard::{
    ShardExit, ShardOptions, ShardRunner, ShardSignals,
};

impl Case {
    /// Plans with `setup`, and reads what it wrote.
    pub(in crate::commands::plan::tests) fn plan(
        &self,
        setup: &Setup,
    ) -> Result<Outcome, Failure> {
        self.attempt_io(setup)
    }

    /// Plans with `setup`: the plan's own failure inside, the harness's out.
    pub(in crate::commands::plan::tests) fn attempt(
        &self,
        setup: &Setup,
    ) -> Attempt<Outcome> {
        match self.attempt_io(setup) {
            Err(Failure::Plan(plan)) => Ok(Err(plan)),
            other => other.map(Ok),
        }
    }

    /// The plan, with this harness's failures too.
    fn attempt_io(&self, setup: &Setup) -> Result<Outcome, Failure> {
        let outcome = self.attempt_unfiled(setup)?;
        let path = self.root().join(".turboshard/plan.json");
        let file = serde_json::from_str(&fs::read_to_string(path)?)?;
        Ok(Outcome { file, ..outcome })
    }

    /// The plan, without reading plan.json, which the outcome holds as null.
    pub(in crate::commands::plan::tests) fn attempt_unfiled(
        &self,
        setup: &Setup,
    ) -> Result<Outcome, Failure> {
        let environment = self.build_environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse_into()?;
        let mut protocol =
            RunnerProtocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut log = Vec::new();
        let planned = PlanCommand::run_plan(
            &inputs,
            &environment,
            &mut protocol,
            &mut log,
        );
        RuntimeBlock::run_case(planned)??;
        let parts = protocol.into_parts();
        let written = String::from_utf8_lossy(&parts.outputs).into_owned();
        let outputs = written
            .parse::<EntryFile>()?
            .latest_values(EntryKeys::IgnoreCase);
        Ok(Outcome {
            outputs,
            summary: String::from_utf8_lossy(&parts.summary).into_owned(),
            log: String::from_utf8_lossy(&log).into_owned(),
            file: Value::Null,
        })
    }

    /// Plans through the command itself, into the runner's files.
    pub(in crate::commands::plan::tests) fn through_the_runners_files(
        &self,
        setup: &Setup,
    ) -> Result<String, Failure> {
        let environment = self.build_environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse_into()?;
        RuntimeBlock::run_case(PlanCommand::run_live(&inputs, &environment))?
            .map_err(|failure| Failure::Command(format!("{failure:?}")))?;
        Ok(fs::read_to_string(self.dir.path().join("output"))?)
    }

    /// Runs every entry in its own clone of the checkout; each must pass.
    pub(in crate::commands::plan::tests) fn run_shards(
        &self,
        entries: &[MatrixEntry],
    ) -> Result<(), Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        let settings = self
            .env_settings()
            .into_iter()
            .map(|(name, value)| (String::from(name), value));
        let settings = TurboSettings::from_pairs(settings);
        for entry in entries {
            let clone = tempfile::tempdir()?;
            let target = clone.path().join("clone");
            GitRunner::clone_of(&self.root(), &target)?;
            let root = AbsoluteSystemPathBuf::try_from(target.as_path())?;
            let options = ShardOptions {
                settings: settings.clone(),
                ..ShardOptions::default()
            };
            let signals = runtime
                .block_on(async { ShardSignals::listen_for_signals() })?;
            let ran = ShardRunner::run_shard_tasks(
                root,
                entry,
                Arc::new(NoSetups),
                options,
                &signals,
            );
            let ran = runtime.block_on(Box::pin(ran))?;
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
        Ok(())
    }
}
