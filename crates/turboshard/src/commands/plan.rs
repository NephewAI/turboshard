//! `command: plan`: hash, ask the cache, plan the shards and report them.

mod archive;
mod config_file;
mod draft;
mod error;
mod evidence;
mod file;
mod gather;
mod github;
mod identity;
mod options;
mod output;
mod planning;
mod publish;
mod setups;
mod tag_site;
mod timing;

use std::io::{self, Write};
use std::process::ExitCode;

use tokio::runtime::Builder;

pub use self::error::PlanFailure;
use self::planning::Planning;
pub use self::setups::{Located, Recipes, SetupProblems};
use super::inputs::PlanInputs;
use crate::actions::protocol::Protocol;
use crate::environment::Environment;
use crate::exit::{Context, Exit, Failure};
use crate::logging::Defused;

/// The plan command.
#[derive(Debug, Clone, Copy)]
pub struct PlanCommand;

impl PlanCommand {
    /// Plans the run: writes the outputs and the summary, and stores plan.json.
    pub fn run(
        inputs: &PlanInputs,
        environment: &Environment,
    ) -> Result<ExitCode, Failure> {
        let mut protocol = Protocol::live(&environment.files)
            .context("couldn't open the runner's files")?;
        let mut log = Defused::new(io::stdout());
        Self::run_with(inputs, environment, &mut protocol, &mut log)
            .context("couldn't plan")?;
        Ok(Exit::Success.code())
    }

    /// Plans the run, writing to the given protocol and log.
    pub fn run_with<L: Write, F: Write>(
        inputs: &PlanInputs,
        environment: &Environment,
        protocol: &mut Protocol<L, F>,
        log: &mut impl Write,
    ) -> Result<(), PlanFailure> {
        let runtime = Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(PlanFailure::Runtime)?;
        let planning = Planning::start(inputs, environment)?;
        runtime.block_on(planning.execute(protocol, log))
    }
}

#[cfg(test)]
mod tests;
