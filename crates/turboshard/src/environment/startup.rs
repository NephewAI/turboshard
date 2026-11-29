//! What turboshard itself reads from the environment, once, at startup.

use std::path::PathBuf;

use turboshard_setups::{ExpressionHelper, RunContext, RunnerContext};

use super::action::Action;
use super::var::Var;
use super::vars::Vars;
use super::{EnvironmentError, Inputs, LogLevel, NoColor, RunnerFiles};

/// What turboshard itself reads from the environment, once, at startup.
#[derive(Debug, Clone)]
pub struct Environment {
    /// The action's inputs, from `INPUT_*`, hyphens kept.
    pub inputs: Inputs,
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
    pub(super) vars: Vars,
}

impl Environment {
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
        let vars: Vars = pairs.into_iter().collect();
        Self::build(vars)
    }

    /// The environment from its variables, for tests and production alike.
    pub(super) fn build(vars: Vars) -> Result<Self, EnvironmentError> {
        Var::require_action(&vars)?;
        Var::require_runner(&vars)?;
        let runner = vars.runner_context()?;
        Ok(Self {
            inputs: Action::read(&vars),
            files: RunnerFiles::from_vars(&vars),
            log: LogLevel::read(&vars, runner.debug)?,
            no_color: NoColor::read(&vars),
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
