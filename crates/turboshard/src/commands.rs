//! The action's commands, chosen by its `command` input.

mod checkout_workspace;
mod command_inputs;
mod gate;
mod github_unavailable_error;
mod installed_binary;
mod plan;
mod run;
mod run_key;

use bolero_generator::TypeGenerator;
use eyre::WrapErr as _;
use serde::Deserialize as _;
use serde::de::IntoDeserializer;

pub use self::checkout_workspace::{CheckoutWorkspace, WorkspaceError};
pub use self::command_inputs::{
    FlagInput, PlanInputs, RunInputs, TaskIds, VarLines, VarsError,
};
pub use self::gate::{
    GateError, GateInputs, GateVerdict, JobCount, JobResult, JobResults,
    NewerRun, PlannedShard, StoredPlan, TaskFailure, VerdictOutcome, WhyFailed,
};
pub use self::github_unavailable_error::GitHubUnavailableError;
pub use self::installed_binary::{InstallError, InstalledBinary};
pub use self::plan::{LocatedCheckError, LocatedCheckErrors, PlanCommandError};
use self::run::ShardRun;
pub use self::run::{
    FailedTasks, MarkdownTable, RunError, RunLog, ShardReport, TableCell,
};
pub use self::run_key::MissingRunVariableError;
use crate::diagnostic_report::DiagnosticReport;
use crate::environment::{ActionInputs, InputError, ProcessEnvironment};
use turboshard_config::StepInput;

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
                            error,
                            "couldn't prepare the shard",
                            environment.no_color,
                        )
                    })?;
                shard.execute_shard().await
            }
            Self::Gate(inputs) => inputs.judge_run(environment).await,
            Self::Install => environment
                .files
                .open_protocol()
                .map_err(InstallError::from)
                .and_then(|mut protocol| {
                    InstalledBinary::try_from(environment)?
                        .put_on_path(&mut protocol)
                })
                .wrap_err("couldn't install turboshard"),
        }
    }
}

#[cfg(test)]
mod tests;
