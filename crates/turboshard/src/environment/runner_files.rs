//! Where the runner collects a step's file commands.

use std::path::PathBuf;

use turboshard_setups::protocol::{
    LiveProtocol, ProtocolError, RunnerProtocol,
};

use super::known_var::KnownVar;
use super::captured_vars::CapturedVars;

/// Where the runner collects a step's file commands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunnerFiles {
    /// `GITHUB_OUTPUT`, the step's outputs.
    pub output: Option<PathBuf>,
    /// `GITHUB_STEP_SUMMARY`, the step's Markdown summary.
    pub summary: Option<PathBuf>,
    /// `GITHUB_ENV`, variables for later steps.
    pub env: Option<PathBuf>,
    /// `GITHUB_PATH`, directories for later steps' `PATH`.
    pub path: Option<PathBuf>,
    /// `GITHUB_STATE`, state for the action's post step.
    pub state: Option<PathBuf>,
}

impl RunnerFiles {
    /// The protocol on stdout and the files the runner named.
    pub fn open_protocol(&self) -> Result<LiveProtocol, ProtocolError> {
        RunnerProtocol::open_live(
            self.output.as_deref(),
            self.summary.as_deref(),
            self.path.as_deref(),
        )
    }

}

impl From<&CapturedVars> for RunnerFiles {
    /// The file commands' paths from `GITHUB_OUTPUT` and its siblings.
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
