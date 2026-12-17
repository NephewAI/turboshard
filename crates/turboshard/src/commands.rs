//! The four commands of the action, how the `command` input picks one, and how
//! each runs.

mod checkout_set;
mod checkout_workspace;
pub(crate) mod gate;
mod github_client;
mod inputs;
mod plan;
mod run;
pub(crate) mod stored;

use bolero_generator::TypeGenerator;
use eyre::{WrapErr as _, eyre};
use serde::Deserialize as _;
use serde::de::IntoDeserializer;

pub use self::checkout_workspace::CheckoutWorkspace;
pub use self::gate::{GateInputs, JobCount};
pub use self::inputs::{CheckoutSetInputs, PlanInputs, RunInputs, VarLines};
pub use self::plan::LocatedCheckErrors;
use self::run::ShardRun;
pub use self::stored::{StoredPlan, TraceStore, UploadTally};
use crate::environment::{ActionInputs, EnvironmentError, ProcessEnvironment};
use turboshard_config::StepInput;
use turboshard_setups::protocol::ActionOutput;

/// # Action Command Name
///
/// The value of the action's `command` input, written in lowercase in the
/// workflow.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, TypeGenerator, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum CommandName {
    /// Hashes the task graph, plans the shards and writes the job matrices.
    Plan,
    /// Runs the tasks of one shard.
    Run,
    /// Reads the results of the other jobs and gives the whole run its verdict.
    Gate,
    /// Reads the shard's checkout set from the stored plan.
    #[serde(rename = "checkout-set")]
    CheckoutSet,
    /// Puts the running binary on `PATH` for later steps.
    Install,
}

/// # Selected Action Command
///
/// A command together with the inputs it needs, read from the step's `INPUT_*`
/// variables.
#[derive(Debug, Clone)]
pub enum ChosenCommand {
    /// The `plan` command with its inputs.
    Plan(PlanInputs),
    /// The `run` command with its inputs, boxed because they are large.
    Run(Box<RunInputs>),
    /// The `gate` command with its inputs.
    Gate(GateInputs),
    /// The `checkout-set` command with its inputs.
    CheckoutSet(CheckoutSetInputs),
    /// The `install` command, which takes no inputs.
    Install,
}

impl TryFrom<&ActionInputs> for CommandName {
    type Error = EnvironmentError;

    /// Reads the `command` input, failing when it is empty or names no command.
    fn try_from(inputs: &ActionInputs) -> Result<Self, EnvironmentError> {
        let given = inputs
            .get_input(&StepInput::from("command"))
            .filter(|given| !given.is_empty());
        let given = given.ok_or(EnvironmentError::NoCommand)?;
        let name = given.trim().into_deserializer();
        Self::deserialize(name).map_err(|_: serde::de::value::Error| {
            EnvironmentError::UnknownCommand {
                given: given.clone(),
            }
        })
    }
}

impl TryFrom<&ProcessEnvironment> for ChosenCommand {
    type Error = EnvironmentError;

    /// Reads the command and its inputs from the runner's `INPUT_*` variables.
    fn try_from(
        environment: &ProcessEnvironment,
    ) -> Result<Self, EnvironmentError> {
        let inputs = &environment.inputs;
        match CommandName::try_from(inputs)? {
            CommandName::Plan => inputs.parse_into().map(Self::Plan),
            CommandName::Run => {
                inputs.parse_into().map(Box::new).map(Self::Run)
            }
            CommandName::Gate => inputs.parse_into().map(Self::Gate),
            CommandName::CheckoutSet => {
                inputs.parse_into().map(Self::CheckoutSet)
            }
            CommandName::Install => Ok(Self::Install),
        }
    }
}

impl ChosenCommand {
    /// Adds the running binary's directory to `PATH` and sets its path as the
    /// `bin` output.
    fn install_binary(environment: &ProcessEnvironment) -> eyre::Result<()> {
        let mut protocol = environment.files.open_protocol()?;
        let binary = environment.executable.as_deref();
        let (directory, path) = binary
            .and_then(|binary| Some((binary.parent()?, binary.to_str()?)))
            .ok_or_else(|| eyre!("couldn't find the running binary"))?;
        protocol.add_path(directory)?;
        Ok(protocol.set_output(ActionOutput::Bin, path)?)
    }

    /// # Run Chosen Command
    ///
    /// Runs the selected command to completion, using the runner's captured
    /// environment. Any failure returns an error that the caller prints and
    /// turns into exit code 1.
    pub async fn run_command(
        self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        match self {
            Self::Plan(inputs) => inputs.run_live(environment).await,
            Self::Run(inputs) => {
                let shard = ShardRun::read_shard(&inputs, environment).await?;
                shard.execute_shard().await
            }
            Self::CheckoutSet(inputs) => {
                inputs.write_checkout_set(environment).await
            }
            Self::Gate(inputs) => inputs.judge_run(environment).await,
            Self::Install => Self::install_binary(environment)
                .wrap_err("couldn't install turboshard"),
        }
    }
}

#[cfg(test)]
mod commands_tests;
