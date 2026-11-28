//! Plans and shards a case runs.

use std::fs;
use std::sync::Arc;

use serde_json::Value;
use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::MatrixEntry;

use super::Case;
use super::Failure;
use super::Outcome;
use super::Setup;
use super::git::Git;
use super::no_setups::NoSetups;
use crate::actions::protocol::{EntryFile, Keys, Protocol};
use crate::commands::{PlanCommand, PlanFailure, PlanInputs};
use crate::environment::{VarName, VarValue};
use crate::exit::Exit;
use crate::turbo::TurboSettings;
use crate::turbo::shard::{Shard, ShardExit, ShardOptions};

impl Case {
    /// Plans with `setup`, and reads what it wrote.
    pub(in crate::commands::plan::tests) fn plan(
        &self,
        setup: &Setup,
    ) -> Result<Outcome, Failure> {
        Ok(self.attempt(setup)?)
    }

    /// Plans with `setup`, giving the command's own failure.
    pub(in crate::commands::plan::tests) fn attempt(
        &self,
        setup: &Setup,
    ) -> Result<Outcome, PlanFailure> {
        self.attempt_io(setup).map_err(|failure| match failure {
            Failure::Plan(plan) => plan,
            other => {
                PlanFailure::Runtime(std::io::Error::other(other.to_string()))
            }
        })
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
        let environment = self.environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse()?;
        let mut protocol =
            Protocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut log = Vec::new();
        PlanCommand::run_with(&inputs, &environment, &mut protocol, &mut log)?;
        let parts = protocol.into_parts();
        let written = String::from_utf8_lossy(&parts.outputs).into_owned();
        let outputs = written.parse::<EntryFile>()?.latest(Keys::IgnoreCase);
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
        let environment = self.environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse()?;
        let code =
            PlanCommand::run(&inputs, &environment).map_err(|failure| {
                Failure::Command(format!("{:?}", failure.report()))
            })?;
        assert_eq!(format!("{code:?}"), format!("{:?}", Exit::Success.code()));
        Ok(fs::read_to_string(self.dir.path().join("output"))?)
    }

    /// Runs every entry in its own clone of the checkout; each must pass.
    pub(in crate::commands::plan::tests) fn run_shards(
        &self,
        entries: &[MatrixEntry],
    ) -> Result<(), Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        let settings = self
            .settings()
            .into_iter()
            .map(|(name, value)| (VarName::from(name), VarValue::from(value)));
        let settings = TurboSettings::from_pairs(settings);
        for entry in entries {
            let clone = tempfile::tempdir()?;
            let target = clone.path().join("clone");
            Git::clone_of(&self.root(), &target)?;
            let root = AbsoluteSystemPathBuf::try_from(target.as_path())?;
            let options = ShardOptions {
                settings: settings.clone(),
                ..ShardOptions::default()
            };
            let ran = Shard::run(root, entry, Arc::new(NoSetups), options);
            let ran = runtime.block_on(Box::pin(ran))?;
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
        Ok(())
    }
}
