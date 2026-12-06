//! Shared by the commands' properties.

pub(crate) mod entry;
pub(crate) mod git;
pub(crate) mod mock;
pub(crate) mod pnpm;

use std::path::Path;

use bolero_generator::TypeGenerator;

use crate::environment::{EnvironmentError, ProcessEnvironment};
pub use crate::tests::support::CaseError;
use crate::tests::support::hosted_step_variables;

/// The inputs and runner files a command runs with.
#[derive(Debug, Clone, TypeGenerator)]
pub struct CommandRunCase {
    /// The command's name as the input spells it.
    pub command: Option<String>,
    /// The gate's `fail` input.
    pub fail: String,
}

impl CommandRunCase {
    /// The environment these inputs make, with the runner's files in place.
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
