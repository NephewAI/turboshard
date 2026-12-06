//! The one place that reads the process environment.

#[macro_use]
mod declare;
mod action;
mod base;
mod environment_error;
mod runner_files;
mod helper;
mod action_inputs;
mod log_level;
mod no_color;
mod reading;
mod run;
mod runner;
mod secret;
mod process_environment;
mod turbo;
mod known_var;
mod captured_vars;

use std::ffi::OsString;
use std::path::PathBuf;

pub use self::action::DeclaredAction;
pub use self::environment_error::{EnvironmentError, ExpectedValueError, VarNames};
pub use self::runner_files::RunnerFiles;
pub use self::action_inputs::{ActionInputs, InputError, JsonInput};
pub use self::log_level::LogLevel;
pub use self::no_color::NoColor;
pub use self::process_environment::ProcessEnvironment;
use self::known_var::KnownVar;
use self::captured_vars::CapturedVars;

impl ProcessEnvironment {
    /// Reads the process environment and the action's inputs, once.
    pub fn read_once() -> Result<Self, EnvironmentError> {
        let text = |(name, value): (OsString, OsString)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        };
        let vars: CapturedVars = std::env::vars_os().filter_map(text).collect();
        let mut environment = Self::build_from_vars(vars)?;
        environment.executable = std::env::current_exe().ok();
        Ok(environment)
    }

    /// The command-line arguments after the program name, for the examples.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::ProcessEnvironment;
    ///
    /// let given = ProcessEnvironment::read_arguments().len();
    /// assert_eq!(given, std::env::args_os().len().saturating_sub(1));
    /// ```
    #[must_use]
    pub fn read_arguments() -> Vec<PathBuf> {
        std::env::args_os().skip(1).map(PathBuf::from).collect()
    }
}

impl ProcessEnvironment {
    /// Every variable `read` looks at: the named ones and each `INPUT_*`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::environment::ProcessEnvironment;
    ///
    /// let names = ProcessEnvironment::variable_names();
    /// assert!(names.contains(&String::from("GITHUB_REPOSITORY")));
    /// assert!(names.contains(&String::from("INPUT_DEFER-TO")));
    /// ```
    #[must_use]
    pub fn variable_names() -> Vec<String> {
        let named = KnownVar::ALL.iter().map(|var| String::from(var.0));
        let inputs = DeclaredAction::variable_names();
        named.chain(inputs).collect()
    }
}
