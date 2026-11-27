//! The action's commands, chosen by its `command` input.

mod gate;
mod inputs;
mod install;
mod run;

use std::process::ExitCode;
use std::str::FromStr;

use bolero_generator::TypeGenerator;

pub use self::gate::{
    Cancelled, Decision, Failed, Gate, GateError, GateInputs, GateIo, JobCount,
    JobResult, JobResults, NewerRun, Outcome, PlannedShard, Reason, StoredPlan,
    Verdict, Why, WhyFailed,
};
pub use self::inputs::{
    ConfigPath, PlanInputs, RunInputs, SampleEvery, Switch, TaskIds, VarLines,
    VarsError,
};
pub use self::install::{Install, InstallError};
pub use self::run::{
    Cancelling, Cell, Connection, Elapsed, FailedStore, Recipes, Run, RunError,
    RunLog, ShardReport, Table, Workspace,
};
use crate::actions::protocol::Message;
use crate::environment::{
    Environment, InputError, InputName, InputValue, Inputs,
};
use crate::exit::{Classified, Context, Exit, Failure};

/// The commands the `command` input names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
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
pub enum Command {
    /// `plan`; its inputs come with the planner's wiring.
    Plan,
    /// `run`.
    Run(Box<RunInputs>),
    /// `gate`.
    Gate(GateInputs),
    /// `install`.
    Install,
}

/// A command that can't run yet.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// Part of a command isn't built.
    #[error("{what} isn't built yet in this version of turboshard")]
    NotBuilt {
        /// What is missing.
        what: Message,
    },
}

impl CommandName {
    /// The command the inputs name.
    pub fn of(inputs: &Inputs) -> Result<Self, InputError> {
        let given = inputs
            .get(&InputName::from("command"))
            .filter(|given| !given.as_ref().is_empty());
        let given = given.ok_or(InputError::NoCommand)?;
        given
            .as_ref()
            .parse()
            .map_err(|()| InputError::UnknownCommand {
                given: InputValue::clone(given),
            })
    }
}

impl FromStr for CommandName {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        match name.trim() {
            "plan" => Ok(Self::Plan),
            "run" => Ok(Self::Run),
            "gate" => Ok(Self::Gate),
            "install" => Ok(Self::Install),
            _ => Err(()),
        }
    }
}

impl Classified for CommandError {
    fn exit(&self) -> Exit {
        Exit::Other
    }
}

impl Command {
    /// The command and its inputs, from the runner's `INPUT_*` variables.
    pub fn from_inputs(environment: &Environment) -> Result<Self, InputError> {
        let inputs = &environment.inputs;
        match CommandName::of(inputs)? {
            CommandName::Plan => Ok(Self::Plan),
            CommandName::Run => inputs.parse().map(Box::new).map(Self::Run),
            CommandName::Gate => inputs.parse().map(Self::Gate),
            CommandName::Install => Ok(Self::Install),
        }
    }

    /// Runs the command and says how the process exits.
    pub fn run(self, environment: &Environment) -> Result<ExitCode, Failure> {
        match self {
            Self::Plan => Err(Self::not_built("the `plan` command")),
            Self::Run(inputs) => Run::run(&inputs, environment),
            Self::Gate(inputs) => Gate::run(&inputs, environment)
                .context("couldn't give the run its verdict"),
            Self::Install => {
                Install::run(environment).context("couldn't install turboshard")
            }
        }
    }

    /// The failure for a command whose wiring comes later.
    fn not_built(what: &str) -> Failure {
        CommandError::NotBuilt {
            what: Message::from(what),
        }
        .into()
    }
}

#[cfg(test)]
mod tests;
