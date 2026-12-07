//! What goes wrong checking a setup, and what goes wrong running one.

use std::io;

use turboshard_config::{ActionRefError, StepId};
use turboshard_plan::CapName;

use crate::expr::ContextName;
use crate::fetch::{DownloadError, RepoSlug};
use crate::protocol::{EntryName, RunnerFile, SourceLine};
use crate::protocol::EntryNameError;
use crate::setup_waits::SetupCycle;

/// What is wrong with a setup's text, found before or while it runs.
///
/// Apart from [`SetupError`] because it is plain data that checks list and
/// tests match on.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidSetupError {
    /// An expression that doesn't parse.
    #[error("`{text}` isn't a valid expression: {reason}")]
    ExprParse {
        /// The expression.
        text: String,
        /// What the parser said.
        reason: String,
    },
    /// A `${{` with no closing `}}`.
    #[error("`${{{{` in `{text}` is never closed; add the closing `}}}}`")]
    ExprUnclosed {
        /// The text it opened in.
        text: String,
    },
    /// The helper refused an expression.
    #[error("{reason}")]
    ExprRejected {
        /// What the helper said.
        reason: String,
    },
    /// The helper couldn't be started or has stopped answering.
    #[error("the expression helper failed: {reason}")]
    ExprHelper {
        /// What went wrong.
        reason: String,
    },
    /// A context `run` can't supply to a setup.
    #[error("reads `{context}`, which turboshard can't see")]
    Unavailable {
        /// The context.
        context: ContextName,
    },
    /// `inputs`, outside a composite action.
    #[error("reads `inputs`, which only a composite action's steps have")]
    InputsOutsideAction,
    /// Two setups' steps share an id.
    #[error(
        "step id `{id}` is also a step of `{first}`; give one of them \
         another id"
    )]
    DuplicateId {
        /// The id.
        id: StepId,
        /// The capability whose step has it first.
        first: CapName,
    },
    /// Two setups for one capability.
    #[error("the capability has two setups; keep one")]
    DuplicateCapability,
    /// A local action with no metadata file.
    #[error("`{dir}` has no action.yml or action.yaml; add one")]
    ActionMissing {
        /// The directory.
        dir: String,
    },
    /// A local action whose metadata file can't be read.
    #[error("couldn't read `{path}`: {reason}")]
    ActionUnreadable {
        /// The file.
        path: String,
        /// Why.
        reason: String,
    },
    /// A local action whose metadata file isn't an action's.
    #[error("`{path}` isn't a valid action: {reason}")]
    ActionInvalid {
        /// The file.
        path: String,
        /// What the parser said.
        reason: String,
    },
    /// A Docker action.
    #[error(
        "`{action}` is a Docker action, which `run` can't run; \
         use a composite or JavaScript action"
    )]
    Docker {
        /// Where the action is, or its image.
        action: String,
    },
    /// An action that is neither composite nor JavaScript.
    #[error(
        "the action runs `{using}`, but only composite and node actions run"
    )]
    Runtime {
        /// What its `using` says.
        using: String,
    },
    /// A `uses` that isn't one `run` can run from here.
    #[error(transparent)]
    Reference(#[from] ActionRefError),
    /// A step only a workflow can run, or written as an expression.
    #[error("{reason}")]
    Unsupported {
        /// Why.
        reason: String,
    },
    /// A read of `steps.<id>` that no setup's step has.
    #[error("reads `steps.{id}`, but no setup has a step `{id}`")]
    UnknownStep {
        /// The id.
        id: StepId,
    },
    /// An `after` naming a capability that has no setup.
    #[error("`after` names `{name}`, which has no setup; define it first")]
    UnknownAfter {
        /// The capability.
        name: CapName,
    },
    /// Setups waiting on each other in a circle.
    #[error("setups wait on each other: {}", SetupCycle(path.clone()))]
    SetupCycle {
        /// The setups, each waiting on the next.
        path: Vec<CapName>,
    },
}

impl InvalidSetupError {
    /// A helper failure with this reason.
    pub(crate) fn from_helper_failure(
        reason: &(impl ToString + ?Sized),
    ) -> Self {
        Self::ExprHelper {
            reason: reason.to_string(),
        }
    }
}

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
