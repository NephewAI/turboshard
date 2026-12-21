//! The process environment type, which holds everything turboshard reads from
//! its environment at startup.

use std::path::{Path, PathBuf};

use tracing_subscriber::filter::LevelFilter;
use turboshard_setups::{
    BaseEnv, ExpressionHelper, RunContext, RunnerContext, RunnerDebug,
};

use super::action::DeclaredAction;
use super::captured::CapturedVars;
use super::known::KnownVar;
use super::{
    ActionInputs, EnvironmentError, GuaranteedRun, NoColor, RunnerFiles,
};

/// # Process Environment
///
/// Everything that turboshard reads from its environment once at startup: the
/// inputs, the runner's file paths, the run and runner contexts, and the
/// logging choices. The raw variables stay private so that only named secrets
/// leave.
#[derive(Debug, Clone)]
pub struct ProcessEnvironment {
    /// The action's inputs, from `INPUT_*`, hyphens kept.
    pub inputs: ActionInputs,
    /// The paths of the files where the runner collects outputs, summaries and
    /// path additions.
    pub files: RunnerFiles,
    /// The run variables that the runner always sets, as plain values.
    pub guaranteed: GuaranteedRun,
    /// The workflow run that the `GITHUB_*` variables describe.
    pub run: RunContext,
    /// The runner that the `RUNNER_*` variables describe.
    pub runner: RunnerContext,
    /// The log level, which is `TURBOSHARD_LOG` when set, else debug under
    /// `RUNNER_DEBUG`, else warn.
    pub log: LevelFilter,
    /// Whether `NO_COLOR` asks for plain text.
    pub no_color: NoColor,
    /// The Node binary and script that evaluate workflow expressions and run
    /// JavaScript actions, which the launcher provides.
    pub expressions: ExpressionHelper,
    /// The path of the running binary, which the install command puts on
    /// `PATH`, or `None` when it is unknown.
    pub executable: Option<PathBuf>,
    /// Every environment variable, kept private so that only named secrets
    /// leave.
    pub(super) vars: CapturedVars,
}

impl ProcessEnvironment {
    /// # Base Environment
    ///
    /// Returns the whole environment, which setup steps inherit. It never
    /// prints its values.
    #[must_use]
    pub fn base_env(&self) -> BaseEnv {
        BaseEnv(self.vars.0.clone())
    }

    /// # Home Directory
    ///
    /// Returns `HOME`, the user's home directory, or `None` when it is unset.
    #[must_use]
    pub fn home_directory(&self) -> Option<String> {
        self.vars.read_text(KnownVar::HOME)
    }

    /// # Trace Shim
    ///
    /// Returns the preload library that records a task's reads, from
    /// `TURBOSHARD_TRACE_SHIM`, which the launcher sets when the action ships
    /// one for this platform; `None` when it is unset.
    #[must_use]
    pub fn trace_shim(&self) -> Option<PathBuf> {
        self.vars.read_path(KnownVar::TRACE_SHIM)
    }

    /// # Workspace Path
    ///
    /// Returns the checkout directory from `GITHUB_WORKSPACE`, which every
    /// environment has because the runner always sets it.
    #[must_use]
    pub fn workspace_path(&self) -> &Path {
        &self.run.workspace
    }

    /// # Environment From Variables
    ///
    /// Builds the environment from name and value pairs, as production and
    /// tests both do. Fails when the pairs do not describe a GitHub Actions
    /// step or a value does not parse.
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, EnvironmentError> {
        let vars: CapturedVars = pairs.into_iter().collect();
        KnownVar::require_action(&vars)?;
        let guaranteed = vars.guaranteed_run()?;
        KnownVar::require_runner(&vars)?;
        let runner = vars.runner_context();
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
            expressions: vars.expression_helper()?,
            executable: None,
            guaranteed,
            run: vars.run_context()?,
            runner,
            vars,
        })
    }
}

#[cfg(test)]
mod process_tests;
