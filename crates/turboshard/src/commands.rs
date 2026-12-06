//! The action's commands, chosen by its `command` input.

mod checkout_workspace;
mod command_inputs;
mod gate;
mod github_unavailable_error;
mod plan;
mod run;
mod run_key;
mod stored_plan;

use bolero_generator::TypeGenerator;
use eyre::{WrapErr as _, eyre};
use serde::Deserialize as _;
use serde::de::IntoDeserializer;

pub use self::checkout_workspace::{CheckoutWorkspace, WorkspaceError};
pub use self::command_inputs::{
    PlanInputs, RunInputs, TaskIds, VarLines, VarsError, VerifyWalks,
};
pub use self::gate::{
    GateError, GateInputs, GateVerdict, JobCount, JobResult, JobResults,
    NewerRun, TaskFailure, VerdictOutcome, WhyFailed,
};
pub use self::github_unavailable_error::GitHubUnavailableError;
pub use self::plan::{LocatedCheckError, LocatedCheckErrors, PlanCommandError};
use self::run::ShardRun;
pub use self::run::{
    FailedTasks, MarkdownTable, RunError, RunLog, ShardReport, TableCell,
};
pub use self::run_key::MissingRunVariableError;
pub use self::stored_plan::{PlannedHash, StoredPlan};
use crate::diagnostic_report::DiagnosticReport;
use crate::environment::{ActionInputs, InputError, ProcessEnvironment};
use turboshard_config::StepInput;
use turboshard_setups::protocol::ActionOutput;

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

impl TryFrom<&ActionInputs> for CommandName {
    type Error = InputError;

    /// The command the inputs name.
    fn try_from(inputs: &ActionInputs) -> Result<Self, InputError> {
        let given = inputs
            .get_input(&StepInput::from("command"))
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

impl TryFrom<&ProcessEnvironment> for ChosenCommand {
    type Error = InputError;

    /// The command and its inputs, from the runner's `INPUT_*` variables.
    fn try_from(environment: &ProcessEnvironment) -> Result<Self, InputError> {
        let inputs = &environment.inputs;
        match CommandName::try_from(inputs)? {
            CommandName::Plan => inputs.parse_into().map(Self::Plan),
            CommandName::Run => {
                inputs.parse_into().map(Box::new).map(Self::Run)
            }
            CommandName::Gate => inputs.parse_into().map(Self::Gate),
            CommandName::Install => Ok(Self::Install),
        }
    }
}

impl ChosenCommand {
    /// Puts the running binary on `PATH` and outputs its path as `bin`.
    fn install_binary(environment: &ProcessEnvironment) -> eyre::Result<()> {
        let mut protocol = environment.files.open_protocol()?;
        let binary = environment.executable.as_deref();
        let (directory, path) = binary
            .and_then(|binary| Some((binary.parent()?, binary.to_str()?)))
            .ok_or_else(|| eyre!("couldn't find the running binary"))?;
        protocol.add_path(directory)?;
        Ok(protocol.set_output(ActionOutput::Bin, path)?)
    }

    /// Runs the command.
    pub async fn run_command(
        self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        match self {
            Self::Plan(inputs) => inputs.run_live(environment).await,
            Self::Run(inputs) => {
                let shard =
                    ShardRun::new(&inputs, environment).map_err(|error| {
                        DiagnosticReport::build_failure_report(
                            &error,
                            environment.no_color,
                        )
                    })?;
                shard.execute_shard().await
            }
            Self::Gate(inputs) => inputs.judge_run(environment).await,
            Self::Install => Self::install_binary(environment)
                .wrap_err("couldn't install turboshard"),
        }
    }
}

#[cfg(test)]
mod tests;
