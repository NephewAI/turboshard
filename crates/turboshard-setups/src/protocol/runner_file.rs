//! The runner's files that file commands go to.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;

/// One of the runner's files that file commands go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerFile {
    /// `GITHUB_OUTPUT`.
    Output,
    /// `GITHUB_STEP_SUMMARY`.
    Summary,
    /// `GITHUB_PATH`.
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
