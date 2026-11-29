//! The action's commands, chosen by its `command` input.

mod gate;
mod inputs;
mod install;
mod plan;
mod run;

use crate::environment::InputName;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use eyre::WrapErr as _;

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
pub use self::plan::{
    Located, PlanCommand, PlanFailure, Recipes, SetupProblems,
};
pub use self::run::{
    Cancelling, Cell, Connection, Elapsed, FailedStore, Run, RunError, RunLog,
    ShardReport, Table, Workspace,
};
use crate::environment::{Environment, InputError, Inputs};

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
    pub fn of(inputs: &Inputs) -> Result<Self, InputError> {
        let given = inputs
            .get(&InputName::from("command"))
            .filter(|given| !given.as_str().is_empty());
        let given = given.ok_or(InputError::NoCommand)?;
        given
            .as_str()
            .parse()
            .map_err(|()| InputError::UnknownCommand {
                given: String::clone(given),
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

impl Command {
    /// The command and its inputs, from the runner's `INPUT_*` variables.
    pub fn from_inputs(environment: &Environment) -> Result<Self, InputError> {
        let inputs = &environment.inputs;
        match CommandName::of(inputs)? {
            CommandName::Plan => inputs.parse_into().map(Self::Plan),
            CommandName::Run => {
                inputs.parse_into().map(Box::new).map(Self::Run)
            }
            CommandName::Gate => inputs.parse_into().map(Self::Gate),
            CommandName::Install => Ok(Self::Install),
        }
    }

    /// Runs the command.
    pub fn run(self, environment: &Environment) -> eyre::Result<()> {
        match self {
            Self::Plan(inputs) => PlanCommand::run(&inputs, environment),
            Self::Run(inputs) => Run::run(&inputs, environment),
            Self::Gate(inputs) => Gate::run(&inputs, environment),
            Self::Install => Install::run(environment)
                .wrap_err("couldn't install turboshard"),
        }
    }
}

#[cfg(test)]
mod tests;
