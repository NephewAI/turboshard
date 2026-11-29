//! Why a step or a setup failed.

use std::io;

use super::action::ActionError;
use super::check::Problem;
use super::expr::ExprError;
use super::fetch::FetchError;
use super::spec::StepId;
use crate::actions::protocol::ProtocolError;
use crate::config::ActionRefError;
use crate::environment::Reason;

/// What went wrong running a step.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RunError {
    /// An expression didn't evaluate.
    #[error(transparent)]
    Expression(#[from] ExprError),
    /// An action's metadata couldn't be read.
    #[error(transparent)]
    Action(#[from] ActionError),
    /// An action `run` can't run: Docker or another runtime.
    #[error(transparent)]
    Unsupported(#[from] Problem),
    /// A `uses` isn't one `run` can use.
    #[error(transparent)]
    Reference(#[from] ActionRefError),
    /// A file command's file was malformed.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    /// A remote action couldn't be fetched.
    #[error(transparent)]
    Fetch(#[from] FetchError),
    /// A file or process failed.
    #[error("{what}: {source}")]
    Io {
        /// What was being done.
        what: Reason,
        /// The error.
        source: io::Error,
    },
    /// The step's process failed.
    #[error("`{step}` exited with {status}")]
    Exit {
        /// The step.
        step: StepId,
        /// How it ended.
        status: Reason,
    },
}

impl RunError {
    /// An I/O failure while doing `what`.
    pub(crate) fn io(
        what: impl Into<String>,
    ) -> impl FnOnce(io::Error) -> Self {
        let what = Reason::from(what.into());
        move |source| Self::Io { what, source }
    }
}
