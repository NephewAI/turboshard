//! Shared test code that builds a command's inputs and runner files.

pub(crate) mod entry;
pub(crate) mod git;
pub(crate) mod mock;
pub(crate) mod pnpm;

use std::path::Path;

use bolero_generator::TypeGenerator;

use crate::environment::{EnvironmentError, ProcessEnvironment};
pub use crate::lib_tests::shared_mocks::CaseError;
use crate::lib_tests::shared_mocks::hosted_step_variables;

/// # Command Run Case
///
/// A generated case with the command name and the `fail` input that a command
/// run uses.
#[derive(Debug, Clone, TypeGenerator)]
pub struct CommandRunCase {
    /// The value of the `command` input, or `None` when it is unset.
    pub command: Option<String>,
    /// The gate's `fail` input.
    pub fail: String,
}

impl CommandRunCase {
    /// # Build Case Environment
    ///
    /// Builds the process environment these inputs make, with the runner's
    /// files placed in `directory` when given.
    pub fn build_environment(
        &self,
        directory: Option<&Path>,
    ) -> Result<ProcessEnvironment, EnvironmentError> {
        let file = |name: &str| {
            directory.map(|d| d.join(name).to_string_lossy().into_owned())
        };
        let pairs = [
            ("INPUT_COMMAND", self.command.clone()),
            ("INPUT_FAIL", Some(self.fail.clone())),
            ("GITHUB_OUTPUT", file("output")),
            ("GITHUB_STEP_SUMMARY", file("summary")),
            ("GITHUB_PATH", file("path")),
        ];
        let set = pairs
            .into_iter()
            .filter_map(|(n, v)| Some((String::from(n), v?)));
        ProcessEnvironment::from_pairs(hosted_step_variables(set))
    }
}
