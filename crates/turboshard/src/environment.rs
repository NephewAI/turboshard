//! The environment module, which reads the process environment and arguments
//! once and exposes them as typed values.

#[macro_use]
mod declare;
mod action;
mod captured;
mod contexts;
mod error;
mod guaranteed_run;
mod inputs;
mod known;
mod no_color;
mod process;
mod runner_files;
mod secret;
mod setup_contexts;

use std::ffi::OsString;
use std::path::PathBuf;

pub use self::error::EnvironmentError;
pub use self::guaranteed_run::GuaranteedRun;
pub use self::inputs::{ActionInputs, JsonInput};
pub use self::no_color::NoColor;
pub use self::process::ProcessEnvironment;
pub use self::runner_files::RunnerFiles;
pub use self::secret::ActionsCacheCredentials;

impl ProcessEnvironment {
    /// # Read Process Environment
    ///
    /// Reads every environment variable and the action's `INPUT_*` inputs once,
    /// and records the running binary's path. Fails when the process is not a
    /// GitHub Actions step or a variable does not parse.
    pub fn read_once() -> Result<Self, EnvironmentError> {
        let text = |(name, value): (OsString, OsString)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        };
        let environment =
            Self::from_pairs(std::env::vars_os().filter_map(text))?;
        Ok(Self {
            executable: std::env::current_exe().ok(),
            ..environment
        })
    }

    /// # Read Command-Line Arguments
    ///
    /// Returns the command-line arguments after the program name, which the
    /// examples use.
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
