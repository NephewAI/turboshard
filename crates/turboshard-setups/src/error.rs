//! This module holds the errors of a setup that fails to run. It also holds
//! the error of a failed setup, which stops its dependents from starting.

use std::io;

use turboshard_plan::CapName;

use crate::fetch::{DownloadError, RepoSlug};
use crate::protocol::{EntryName, RunnerFile, SourceLine};

mod invalid;

pub use invalid::InvalidSetupError;

/// # Setup Run Error
///
/// The reason that a setup or one of its steps could not run.
#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    /// The text of the setup is wrong.
    #[error(transparent)]
    Invalid(#[from] InvalidSetupError),
    /// A file operation or a process of a step failed.
    #[error("{what}")]
    StepIo {
        /// What the step was doing when the failure happened.
        what: String,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// The process of a step ended unsuccessfully.
    #[error("`{step}` exited with {status}")]
    Exit {
        /// The label of the step.
        step: String,
        /// How the process ended, such as an exit code or a signal.
        status: String,
    },
    /// A write to a runner file or to the log, or an open, failed.
    #[error("couldn't write to the runner's files or log")]
    Io(#[from] io::Error),
    /// The value of an output could not be serialized.
    #[error("couldn't serialize an output as JSON")]
    Json(#[from] serde_json::Error),
    /// A line of a file command's file is neither a `name=value` entry nor a
    /// `name<<DELIMITER` entry.
    #[error(
        "line {line}: `{text}` is neither `name=value` nor `name<<DELIMITER`"
    )]
    BadEntry {
        /// The line number in the file.
        line: SourceLine,
        /// The text of the line.
        text: String,
    },
    /// The closing delimiter of a heredoc value never appears.
    #[error(
        "the value of `{name}` never ends: no later line holds its delimiter"
    )]
    Unterminated {
        /// The entry whose value was open when the file ended.
        name: EntryName,
    },
    /// The directory for `GITHUB_PATH` cannot fit in the one-line path file.
    #[error("a directory for the path file must be text without line breaks")]
    BadPath,
    /// The runner did not set the variable that names a file.
    #[error("{file} isn't set: this isn't a GitHub Actions step")]
    NoFile {
        /// The file whose variable is missing.
        file: RunnerFile,
    },
    /// A remote action was used but the run has no GitHub client to fetch it.
    #[error("`{slug}@{at}` is a remote action, but `run` has no GitHub client")]
    NoClient {
        /// The repository of the action.
        slug: RepoSlug,
        /// The commit, tag or branch of the action.
        at: String,
    },
    /// The `RUNNER_TOOL_CACHE` variable is not set, so a remote action has
    /// nowhere to be stored.
    #[error(
        "RUNNER_TOOL_CACHE isn't set, so there is nowhere to keep \
         `{slug}@{at}`; run on a GitHub Actions runner"
    )]
    NoToolCache {
        /// The repository of the action.
        slug: RepoSlug,
        /// The commit, tag or branch of the action.
        at: String,
    },
    /// The download of a remote action failed.
    #[error("couldn't download `{slug}@{at}`")]
    Download {
        /// The repository of the action.
        slug: RepoSlug,
        /// The commit, tag or branch of the action.
        at: String,
        /// What the GitHub API reported.
        #[source]
        error: DownloadError,
    },
    /// Unpacking the archive of a remote action failed.
    #[error("couldn't unpack `{slug}@{at}`: {reason}")]
    Unpack {
        /// The repository of the action.
        slug: RepoSlug,
        /// The commit, tag or branch of the action.
        at: String,
        /// Why the unpacking failed.
        reason: String,
    },
    /// The event file is not valid JSON.
    #[error("couldn't read the event file: {reason}")]
    BadEventFile {
        /// What went wrong while reading the file.
        reason: String,
    },
    /// The runner has no temp directory for the files of a step.
    #[error(
        "RUNNER_TEMP isn't set, so there is nowhere to keep the files of a \
         step; run on a GitHub Actions runner"
    )]
    NoRunnerTemp,
    /// A `cancel` stopped the step's process.
    #[error("the step was cancelled")]
    Cancelled,
    /// The task of a background step ended without reporting how it went.
    #[error("the background step `{step}` stopped without finishing")]
    BackgroundStopped {
        /// The label of the step.
        step: String,
    },
}

impl SetupError {
    /// Wraps an I/O error with a description of what was being done.
    pub(crate) fn from_io_context(
        what: impl Into<String>,
    ) -> impl FnOnce(io::Error) -> Self {
        let what = what.into();
        move |source| Self::StepIo { what, source }
    }
}

/// # Failed Setup Error
///
/// A setup that failed, so the tasks that need it fail without starting.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}` failed: {reason}")]
pub struct FailedSetupError {
    /// The capability whose setup failed.
    pub capability: CapName,
    /// What went wrong, as a message.
    pub reason: String,
}
