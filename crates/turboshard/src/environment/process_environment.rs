//! What turboshard itself reads from the environment, once, at startup.

use std::path::{Path, PathBuf};

use tracing_subscriber::filter::LevelFilter;
use turboshard_setups::{
    BaseEnv, ExpressionHelper, RunContext, RunnerContext, RunnerDebug,
};

use super::action::DeclaredAction;
use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;
use super::{ActionInputs, EnvironmentError, NoColor, RunnerFiles};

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
    pub log: LevelFilter,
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

    /// The whole environment, for setups to inherit; it never prints.
    #[must_use]
    pub fn base_env(&self) -> BaseEnv {
        BaseEnv(self.vars.0.clone())
    }

    /// The checkout: `GITHUB_WORKSPACE`.
    #[must_use]
    pub fn workspace_path(&self) -> Option<&Path> {
        self.run.workspace.as_deref()
    }

    /// Builds the environment from variables, for tests and production alike.
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, EnvironmentError> {
        let vars: CapturedVars = pairs.into_iter().collect();
        KnownVar::require_action(&vars)?;
        KnownVar::require_runner(&vars)?;
        let runner = vars.runner_context()?;
        Ok(Self {
            inputs: DeclaredAction::read_from_vars(&vars),
            files: RunnerFiles::from(&vars),
            log: vars.read_parsed(KnownVar::LOG)?.unwrap_or(
                match runner.debug {
                    RunnerDebug::On => LevelFilter::DEBUG,
                    RunnerDebug::Off => LevelFilter::WARN,
                },
            ),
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
