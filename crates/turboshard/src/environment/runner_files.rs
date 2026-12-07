//! The paths of the files where the runner collects a step's outputs, summary,
//! environment, path and state.

use std::path::PathBuf;
use turboshard_setups::SetupError;

use turboshard_setups::protocol::{LiveProtocol, RunnerProtocol};

use super::captured::CapturedVars;
use super::known::KnownVar;

/// # Runner File Commands
///
/// The files that the runner reads after a step to collect its outputs,
/// summary, environment changes, path additions and state. A path is `None`
/// when the runner did not set it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunnerFiles {
    /// The `GITHUB_OUTPUT` file, which holds the step's outputs.
    pub output: Option<PathBuf>,
    /// The `GITHUB_STEP_SUMMARY` file, which holds the step's Markdown summary.
    pub summary: Option<PathBuf>,
    /// The `GITHUB_ENV` file, which holds variables for later steps.
    pub env: Option<PathBuf>,
    /// The `GITHUB_PATH` file, which holds directories to add to the `PATH` of
    /// later steps.
    pub path: Option<PathBuf>,
    /// The `GITHUB_STATE` file, which holds state for the action's post step.
    pub state: Option<PathBuf>,
}

impl RunnerFiles {
    /// # Open Runner Protocol
    ///
    /// Opens the workflow-command protocol on stdout together with the output,
    /// summary and path files that the runner named.
    pub fn open_protocol(&self) -> Result<LiveProtocol, SetupError> {
        RunnerProtocol::open_live(
            self.output.as_deref(),
            self.summary.as_deref(),
            self.path.as_deref(),
        )
    }
}

impl From<&CapturedVars> for RunnerFiles {
    /// Reads the file command paths from `GITHUB_OUTPUT` and the related
    /// variables.
    fn from(vars: &CapturedVars) -> Self {
        Self {
            output: vars.read_path(KnownVar::OUTPUT),
            summary: vars.read_path(KnownVar::STEP_SUMMARY),
            env: vars.read_path(KnownVar::ENV),
            path: vars.read_path(KnownVar::PATH),
            state: vars.read_path(KnownVar::STATE),
        }
    }
}
