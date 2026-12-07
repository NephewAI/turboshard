//! What goes wrong checking a setup, and what goes wrong running one.

use std::io;

use turboshard_plan::CapName;

use crate::fetch::{DownloadError, RepoSlug};
use crate::protocol::{EntryName, EntryNameError, RunnerFile, SourceLine};

mod invalid;

pub use invalid::InvalidSetupError;

/// Why a setup or one of its steps couldn't run.
#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    /// The setup's text is wrong.
    #[error(transparent)]
    Invalid(#[from] InvalidSetupError),
    /// A file or process failed.
    #[error("{what}")]
    StepIo {
        /// What was being done.
        what: String,
        /// The error.
        source: io::Error,
    },
    /// The step's process failed.
    #[error("`{step}` exited with {status}")]
    Exit {
        /// The step.
        step: String,
        /// How it ended.
        status: String,
    },
    /// A write or open failed.
    #[error("couldn't write to the runner's files or log")]
    Io(#[from] io::Error),
    /// An output's value didn't serialize.
    #[error("couldn't serialize an output as JSON")]
    Json(#[from] serde_json::Error),
    /// A line of a file command's file is neither entry form.
    #[error(
        "line {line}: `{text}` is neither `name=value` nor `name<<DELIMITER`"
    )]
    BadEntry {
        /// Its line number.
        line: SourceLine,
        /// The line.
        text: String,
    },
    /// A heredoc's closing delimiter never comes.
    #[error(
        "the value of `{name}` never ends: no later line holds its delimiter"
    )]
    Unterminated {
        /// The entry that was open.
        name: EntryName,
    },
    /// A name that no entry can have.
    #[error(transparent)]
    Name(#[from] EntryNameError),
    /// A directory for `GITHUB_PATH` that a one-line file can't hold.
    #[error("a directory for the path file must be text without line breaks")]
    BadPath,
    /// The runner didn't set the variable naming a file.
    #[error("{file} isn't set: this isn't a GitHub Actions step")]
    NoFile {
        /// The file that is missing.
        file: RunnerFile,
    },
    /// A remote action with no API client to fetch it.
    #[error("`{slug}@{at}` is a remote action, but `run` has no GitHub client")]
    NoClient {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
    },
    /// `RUNNER_TOOL_CACHE` is unset.
    #[error(
        "RUNNER_TOOL_CACHE isn't set, so there is nowhere to keep \
         `{slug}@{at}`; run on a GitHub Actions runner"
    )]
    NoToolCache {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
    },
    /// The download failed.
    #[error("couldn't download `{slug}@{at}`")]
    Download {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
        /// What the API said.
        #[source]
        error: DownloadError,
    },
    /// Unpacking failed.
    #[error("couldn't unpack `{slug}@{at}`: {reason}")]
    Unpack {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
        /// Why.
        reason: String,
    },
    /// The event file isn't JSON.
    #[error("couldn't read the event file: {reason}")]
    BadEventFile {
        /// What went wrong.
        reason: String,
    },
    /// The matrix entry didn't serialize.
    #[error("the shard entry isn't JSON: {reason}")]
    BadMatrixEntry {
        /// What went wrong.
        reason: String,
    },
}

impl SetupError {
    /// An I/O failure while doing `what`.
    pub(crate) fn from_io_context(
        what: impl Into<String>,
    ) -> impl FnOnce(io::Error) -> Self {
        let what = what.into();
        move |source| Self::StepIo { what, source }
    }
}

/// A setup that failed, so the tasks that need it fail without starting.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}` failed: {reason}")]
pub struct FailedSetupError {
    /// The capability whose setup failed.
    pub capability: CapName,
    /// What went wrong.
    pub reason: String,
}
