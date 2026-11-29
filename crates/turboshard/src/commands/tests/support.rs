//! Shared by the commands' properties.

pub(crate) mod annotated;
pub(crate) mod git;
pub(crate) mod mock;
pub(crate) mod pnpm;

use std::io;
use std::path::Path;

use bolero_generator::TypeGenerator;

use crate::commands::{GateError, InstallError, PlanFailure, RunError};
use crate::environment::{EnvironmentError, InputError, ProcessEnvironment};
use crate::tests::support::hosted_step_variables;
use turboshard_setups::protocol::ProtocolError;
use turboshard_turbo::cache::CacheError;
use turboshard_turbo::graph::GraphError;
use turboshard_turbo::shard::ShardError;

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// The environment didn't build.
    #[error(transparent)]
    ProcessEnvironment(#[from] EnvironmentError),
    /// The inputs didn't parse.
    #[error(transparent)]
    Input(#[from] InputError),
    /// The gate couldn't decide.
    #[error(transparent)]
    Gate(#[from] GateError),
    /// The run or the gate's reading failed.
    #[error(transparent)]
    Run(#[from] RunError),
    /// The plan failed.
    #[error(transparent)]
    Plan(#[from] PlanFailure),
    /// The protocol failed.
    #[error(transparent)]
    RunnerProtocol(#[from] ProtocolError),
    /// Install failed.
    #[error(transparent)]
    Install(#[from] InstallError),
    /// A file or directory failed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// A path was not absolute.
    #[error(transparent)]
    Path(#[from] turboshard_turbo::PathError),
    /// Turbo's graph failed.
    #[error(transparent)]
    Graph(#[from] GraphError),
    /// The cache failed.
    #[error(transparent)]
    Cache(#[from] CacheError),
    /// A shard failed to run.
    #[error(transparent)]
    Shard(#[from] ShardError),
    /// JSON failed.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A command exited unsuccessfully.
    #[error("`{0}` failed")]
    Command(String),
    /// An expected value wasn't there.
    #[error("missing {0}")]
    Missing(&'static str),
    /// A command that should have produced something didn't.
    #[error("the command produced the wrong kind of result")]
    Unexpected,
}

/// The inputs and runner files a command runs with.
#[derive(Debug, Clone, TypeGenerator)]
pub struct CommandRunCase {
    /// The command's name as the input spells it.
    pub command: Option<String>,
    /// The gate's `fail` input.
    pub fail: String,
}

impl CommandRunCase {
    /// The environment these inputs make, with the runner's files in place.
    pub fn build_environment(
        &self,
        directory: Option<&Path>,
    ) -> Result<ProcessEnvironment, EnvironmentError> {
        let file = |name: &str| {
            directory.map(|d| d.join(name).to_string_lossy().into_owned())
        };
        let pairs = [
            ("INPUT_COMMAND", self.command.clone()),
            ("INPUT_FAIL", Some(self.fail.clone())),
            ("GITHUB_OUTPUT", file("output")),
            ("GITHUB_STEP_SUMMARY", file("summary")),
            ("GITHUB_PATH", file("path")),
        ];
        let set = pairs
            .into_iter()
            .filter_map(|(n, v)| Some((String::from(n), v?)));
        ProcessEnvironment::from_pairs(hosted_step_variables(set))
    }
}
