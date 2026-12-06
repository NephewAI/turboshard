//! What turboshard itself reads from the environment, once, at startup.

use std::path::PathBuf;

use turboshard_setups::{ExpressionHelper, RunContext, RunnerContext};

use super::action::DeclaredAction;
use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;
use super::{ActionInputs, EnvironmentError, LogLevel, NoColor, RunnerFiles};

/// What turboshard itself reads from the environment, once, at startup.
#[derive(Debug, Clone)]
pub struct ProcessEnvironment {
    /// The action's inputs, from `INPUT_*`, hyphens kept.
    pub inputs: ActionInputs,
    /// The runner's file commands.
    pub files: RunnerFiles,
    /// The workflow run.
    pub run: RunContext,
    /// The runner.
    pub runner: RunnerContext,
    /// `TURBOSHARD_LOG`, else debug under `RUNNER_DEBUG`, else warn.
    pub log: LogLevel,
    /// Whether `NO_COLOR` is set.
    pub no_color: NoColor,
    /// The Node and script that evaluate expressions, from the launcher.
    pub expressions: Option<ExpressionHelper>,
    /// The running binary, which install puts on `PATH`.
    pub executable: Option<PathBuf>,
    /// Every variable, kept private so only named secrets leave.
    pub(super) vars: CapturedVars,
}

impl ProcessEnvironment {
    /// The same environment with the running binary at `path`.
    #[must_use]
    pub fn with_executable(self, path: PathBuf) -> Self {
        Self {
            executable: Some(path),
            ..self
        }
    }

    /// Builds the environment from given variables, as tests do.
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, EnvironmentError> {
        let vars: CapturedVars = pairs.into_iter().collect();
        Self::try_from(vars)
    }
}

impl TryFrom<CapturedVars> for ProcessEnvironment {
    type Error = EnvironmentError;

    /// The environment from its variables, for tests and production alike.
    fn try_from(vars: CapturedVars) -> Result<Self, EnvironmentError> {
        KnownVar::require_action(&vars)?;
        KnownVar::require_runner(&vars)?;
        let runner = vars.runner_context()?;
        Ok(Self {
            inputs: DeclaredAction::read_from_vars(&vars),
            files: RunnerFiles::from(&vars),
            log: LogLevel::read_from_vars(&vars, runner.debug)?,
            no_color: NoColor::from(&vars),
            expressions: vars.expression_helper(),
            executable: None,
            run: vars.run_context()?,
            runner,
            vars,
        })
    }
}

#[cfg(test)]
mod tests;
