//! The one place that reads the process environment.

#[macro_use]
mod declare;
mod action;
mod captured;
mod contexts;
mod error;
mod inputs;
mod known;
mod no_color;
mod process;
mod runner_files;
mod secret;

use std::ffi::OsString;
use std::path::PathBuf;

pub use self::error::EnvironmentError;
pub use self::inputs::{ActionInputs, JsonInput};
pub use self::no_color::NoColor;
pub use self::process::ProcessEnvironment;
pub use self::runner_files::RunnerFiles;

impl ProcessEnvironment {
    /// Reads the process environment and the action's inputs, once.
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
