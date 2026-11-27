//! What turboshard itself reads from the environment, once, at startup.

use std::path::PathBuf;

use super::var::Var;
use super::vars::Vars;
use super::{
    EnvironmentError, Fault, InputName, Inputs, LogLevel, NoColor,
    NoMatchingBuild, RunContext, RunnerContext, RunnerFiles, Secret, VarName,
    VarValue,
};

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
    /// `TURBOSHARD_NO_MATCHING_BUILD`, set when no build fits the repo's turbo.
    pub no_matching_build: Option<NoMatchingBuild>,
    /// Whether `NO_COLOR` is set.
    pub no_color: NoColor,
    /// The fault the tests inject, if any.
    pub fault: Fault,
    /// The running binary, which install puts on `PATH`.
    pub executable: Option<PathBuf>,
    /// Where the process started, the shard's fallback workspace.
    pub working_directory: Option<PathBuf>,
    /// The command-line arguments after the program name.
    pub arguments: Vec<PathBuf>,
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
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::environment::{Environment, LogLevel, VarName, VarValue};
    ///
    /// let pairs = [("RUNNER_DEBUG", "1"), ("TURBO_TOKEN", "s3cret")];
    /// let environment = Environment::from_pairs(
    ///     pairs.map(|(n, v)| (VarName::from(n), VarValue::from(v))),
    /// )
    /// .unwrap();
    /// assert_eq!(environment.log, LogLevel::Debug);
    /// assert!(environment.secret(&VarName::from("TURBO_TOKEN")).is_some());
    /// ```
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (VarName, VarValue)>,
    ) -> Result<Self, EnvironmentError> {
        let vars: Vars = pairs.into_iter().collect();
        let inputs = vars.inputs();
        Self::build(vars, inputs)
    }

    /// The environment from its variables and the inputs read for the action.
    pub(super) fn build(
        vars: Vars,
        inputs: Inputs,
    ) -> Result<Self, EnvironmentError> {
        let run = RunContext::from_vars(&vars)?;
        Var::require_on_github(&vars, run.host)?;
        let runner = RunnerContext::from_vars(&vars)?;
        Ok(Self {
            inputs,
            files: RunnerFiles::from_vars(&vars),
            log: LogLevel::read(&vars, runner.debug)?,
            no_matching_build: vars.text(Var::NO_MATCHING_BUILD),
            no_color: NoColor::read(&vars),
            fault: Fault::read(&vars)?,
            executable: None,
            working_directory: None,
            arguments: Vec::new(),
            run,
            runner,
            vars,
        })
    }

    /// The variable named, for a pool's `token-env`; the rest stays private.
    #[must_use]
    pub fn secret(&self, name: &VarName) -> Option<Secret> {
        self.vars
            .get(name)
            .map(|value| Secret::from(value.to_string()))
    }

    /// The `github-token` input, which the action defaults to the job's token.
    #[must_use]
    pub fn github_token(&self) -> Option<Secret> {
        let token = self.inputs.get(&InputName::from("github-token"))?;
        Some(Secret::from(token.to_string()))
    }
}

#[cfg(test)]
mod tests;
