//! This module holds the error for a setup whose text is wrong.

use turboshard_config::{ActionRefError, StepId};
use turboshard_plan::CapName;

use crate::check::waits::SetupCycle;
use crate::expr::ContextName;

/// # Invalid Setup Error
///
/// What is wrong with the text of a setup, found before the shards run or while
/// a step runs.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidSetupError {
    /// An expression does not parse.
    #[error("`{text}` isn't a valid expression: {reason}")]
    ExprParse {
        /// The expression text.
        text: String,
        /// What the parser reported.
        reason: String,
    },
    /// A `${{` has no closing `}}`.
    #[error("`${{{{` in `{text}` is never closed; add the closing `}}}}`")]
    ExprUnclosed {
        /// The text in which the expression opened.
        text: String,
    },
    /// The expression helper refused an expression.
    #[error("{reason}")]
    ExprRejected {
        /// What the helper reported.
        reason: String,
    },
    /// The expression helper could not start or stopped answering.
    #[error("the expression helper failed: {reason}")]
    ExprHelper {
        /// What went wrong with the helper.
        reason: String,
    },
    /// The setup reads a context that `run` cannot supply to a setup.
    #[error("reads `{context}`, which turboshard can't see")]
    Unavailable {
        /// The context that was read.
        context: ContextName,
    },
    /// The setup reads `inputs` outside a composite action.
    #[error("reads `inputs`, which only a composite action's steps have")]
    InputsOutsideAction,
    /// Two setups have a step with the same id.
    #[error(
        "step id `{id}` is also a step of `{first}`; give one of them \
         another id"
    )]
    DuplicateId {
        /// The step id.
        id: StepId,
        /// The capability whose step has the id first.
        first: CapName,
    },
    /// Two setups are defined for the same capability.
    #[error("the capability has two setups; keep one")]
    DuplicateCapability,
    /// A local action has no metadata file.
    #[error("`{dir}` has no action.yml or action.yaml; add one")]
    ActionMissing {
        /// The directory of the action.
        dir: String,
    },
    /// The metadata file of a local action cannot be read.
    #[error("couldn't read `{path}`: {reason}")]
    ActionUnreadable {
        /// The path of the file.
        path: String,
        /// Why the file could not be read.
        reason: String,
    },
    /// The metadata file of a local action is not a valid action.
    #[error("`{path}` isn't a valid action: {reason}")]
    ActionInvalid {
        /// The path of the file.
        path: String,
        /// What the parser reported.
        reason: String,
    },
    /// The setup uses a Docker action, which `run` cannot run.
    #[error(
        "`{action}` is a Docker action, which `run` can't run; \
         use a composite or JavaScript action"
    )]
    Docker {
        /// The location or the image of the action.
        action: String,
    },
    /// The action is neither a composite nor a JavaScript action.
    #[error(
        "the action runs `{using}`, but only composite and node actions run"
    )]
    Runtime {
        /// The `using` value of the action.
        using: String,
    },
    /// A `uses` value is not one that `run` can run from here.
    #[error(transparent)]
    Reference(#[from] ActionRefError),
    /// A step needs a workflow to run, or is written as an expression.
    #[error("{reason}")]
    Unsupported {
        /// Why the step is not supported.
        reason: String,
    },
    /// A step reads `steps.<id>` but no setup has a step with that id.
    #[error("reads `steps.{id}`, but no setup has a step `{id}`")]
    UnknownStep {
        /// The step id that was read.
        id: StepId,
    },
    /// An `after` names a capability that has no setup.
    #[error("`after` names `{name}`, which has no setup; define it first")]
    UnknownAfter {
        /// The capability that was named.
        name: CapName,
    },
    /// Setups wait on each other in a circle.
    #[error("setups wait on each other: {}", SetupCycle(path.clone()))]
    SetupCycle {
        /// The setups of the cycle, each waiting on the next.
        path: Vec<CapName>,
    },
}

impl InvalidSetupError {
    /// Creates an expression helper failure with this reason.
    pub(crate) fn from_helper_failure(
        reason: &(impl ToString + ?Sized),
    ) -> Self {
        Self::ExprHelper {
            reason: reason.to_string(),
        }
    }
}
