//! The one place that reads the process environment.

mod action;
mod base;
mod error;
mod fault;
mod files;
mod host;
mod inputs;
mod level;
mod names;
mod reading;
mod run;
mod runner;
mod secret;
mod startup;
mod var;
mod vars;

use std::ffi::OsString;
use std::path::PathBuf;

pub use self::action::Action;
pub use self::error::{EnvironmentError, Expected, VarNames};
pub use self::fault::Fault;
pub use self::files::RunnerFiles;
pub use self::host::{Host, NoColor};
pub use self::inputs::{
    FieldError, InputError, InputName, InputValue, Inputs, JsonInput,
};
pub use self::level::LogLevel;
pub use self::names::{
    Actor, ApiUrl, BaseRef, EventName, GitRef, HeadRef, JobId, NoMatchingBuild,
    Reason, RefName, RepoOwner, Repository, RunAttempt, RunId, RunNumber,
    RunnerName, ServerUrl, Sha, VarName, VarValue, WorkflowName, WorkflowRef,
};
pub use self::run::RunContext;
pub use self::runner::{RunnerArch, RunnerContext, RunnerDebug, RunnerOs};
pub use self::secret::Secret;
pub use self::startup::Environment;
use self::var::Var;
use self::vars::Vars;

impl Environment {
    /// Reads the process environment and the action's inputs, once.
    pub fn read() -> Result<Self, EnvironmentError> {
        let text = |(name, value): (OsString, OsString)| {
            Some((
                VarName::from(name.into_string().ok()?),
                VarValue::from(value.into_string().ok()?),
            ))
        };
        let vars: Vars = std::env::vars_os().filter_map(text).collect();
        let mut environment = Self::build(vars, Action::read()?)?;
        environment.executable = std::env::current_exe().ok();
        environment.working_directory = std::env::current_dir().ok();
        environment.arguments =
            std::env::args_os().skip(1).map(PathBuf::from).collect();
        Ok(environment)
    }
}

impl Environment {
    /// Every variable `read` looks at: the named ones and each `INPUT_*`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::environment::{Environment, VarName};
    ///
    /// let names = Environment::variable_names();
    /// assert!(names.contains(&VarName::from("GITHUB_REPOSITORY")));
    /// assert!(names.contains(&VarName::from("INPUT_DEFER-TO")));
    /// ```
    #[must_use]
    pub fn variable_names() -> Vec<VarName> {
        let named = Var::ALL.iter().map(|var| VarName::from(var.0));
        let inputs = Action::INPUT_NAMES.iter().map(|name| {
            VarName::from(format!("INPUT_{}", name.to_uppercase()))
        });
        named.chain(inputs).collect()
    }
}

impl Host {
    /// The host of this process, read before the environment is built.
    #[must_use]
    pub fn of_process() -> Self {
        let value = std::env::var(Var::ACTIONS.0).ok();
        Self::of(value.as_deref())
    }
}

#[cfg(test)]
mod tests;
