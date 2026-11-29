//! The action's commands, chosen by its `command` input.

mod gate;
mod github;
mod inputs;
mod install;
mod plan;
mod run;
mod run_key;
mod workspace;

use bolero_generator::TypeGenerator;
use eyre::WrapErr as _;
use serde::Deserialize as _;
use serde::de::IntoDeserializer;

pub use self::gate::{
    GateCommand, GateError, GateInputs, GateIo, GateVerdict, JobCount,
    JobResult, JobResults, NewerRun, PlannedShard, StoredPlan, TaskFailure,
    VerdictOutcome, WhyFailed,
};
pub use self::github::GitHubUnavailable;
pub use self::inputs::{
    FlagInput, PlanInputs, RunInputs, SampleEvery, TaskIds, VarLines, VarsError,
};
pub use self::install::{InstallCommand, InstallError};
pub use self::plan::{
    LocatedSetupProblems, PlanCommand, PlanFailure, SetupProblems,
};
pub use self::run::{
    FailedStore, FailedTasks, MarkdownTable, RunCommand, RunError, RunLog,
    ShardReport, TableCell,
};
pub use self::run_key::MissingRunVariable;
pub(crate) use self::run_key::RunKeys;
pub use self::workspace::{CheckoutWorkspace, WorkspaceError};
use crate::environment::{ActionInputs, InputError, ProcessEnvironment};
use turboshard_setups::InputName;

/// The commands the `command` input names.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, TypeGenerator, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum CommandName {
    /// Hash the graph, plan the shards and write the matrices.
    Plan,
    /// Run one shard's tasks.
    Run,
    /// Give the run its verdict.
    Gate,
    /// Put the binary on `PATH`.
    Install,
}

/// A command and its inputs.
#[derive(Debug, Clone)]
pub enum ChosenCommand {
    /// `plan`.
    Plan(PlanInputs),
    /// `run`.
    Run(Box<RunInputs>),
    /// `gate`.
    Gate(GateInputs),
    /// `install`.
    Install,
}

impl CommandName {
    /// The command the inputs name.
    pub fn parse_inputs(inputs: &ActionInputs) -> Result<Self, InputError> {
        let given = inputs
            .get_input(&InputName::from("command"))
            .filter(|given| !given.is_empty());
        let given = given.ok_or(InputError::NoCommand)?;
        let name = given.trim().into_deserializer();
        Self::deserialize(name).map_err(|_: serde::de::value::Error| {
            InputError::UnknownCommand {
                given: given.clone(),
            }
        })
    }
}

impl ChosenCommand {
    /// The command and its inputs, from the runner's `INPUT_*` variables.
    pub fn from_inputs(
        environment: &ProcessEnvironment,
    ) -> Result<Self, InputError> {
        let inputs = &environment.inputs;
        match CommandName::parse_inputs(inputs)? {
            CommandName::Plan => inputs.parse_into().map(Self::Plan),
            CommandName::Run => {
                inputs.parse_into().map(Box::new).map(Self::Run)
            }
            CommandName::Gate => inputs.parse_into().map(Self::Gate),
            CommandName::Install => Ok(Self::Install),
        }
    }

    /// Runs the command.
    pub async fn run_command(
        self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        match self {
            Self::Plan(inputs) => {
                PlanCommand::run_live(&inputs, environment).await
            }
            Self::Run(inputs) => {
                RunCommand::run_shard(&inputs, environment).await
            }
            Self::Gate(inputs) => {
                GateCommand::run_gate(&inputs, environment).await
            }
            Self::Install => InstallCommand::put_binary_on_path(environment)
                .wrap_err("couldn't install turboshard"),
        }
    }
}

#[cfg(test)]
mod tests;
