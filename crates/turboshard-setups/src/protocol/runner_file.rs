//! This module names the runner's files that file commands write to.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;

/// # Runner File Kind
///
/// One of the runner's files that file commands go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerFile {
    /// The `GITHUB_OUTPUT` file.
    Output,
    /// The `GITHUB_STEP_SUMMARY` file.
    Summary,
    /// The `GITHUB_PATH` file.
    Path,
}

impl Display for RunnerFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Output => "GITHUB_OUTPUT",
            Self::Summary => "GITHUB_STEP_SUMMARY",
            Self::Path => "GITHUB_PATH",
        })
    }
}
