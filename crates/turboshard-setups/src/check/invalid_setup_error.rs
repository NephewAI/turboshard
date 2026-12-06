//! What is wrong with a setup, and what to change.

use turboshard_config::StepId;
use turboshard_plan::CapName;

use crate::action_dir::ActionError;
use crate::expr::{ContextName, ExprError};
use crate::setup_waits::SetupCycle;
use turboshard_config::ActionRefError;

/// What is wrong with a setup.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidSetupError {
    /// A `${{ }}` that doesn't parse, or isn't closed.
    #[error(transparent)]
    Expression(ExprError),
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
    #[error("step id `{id}` is also a step of `{first}`")]
    DuplicateId {
        /// The id.
        id: StepId,
        /// The capability whose step has it first.
        first: CapName,
    },
    /// Two setups for one capability.
    #[error("the capability has two setups")]
    DuplicateCapability,
    /// A local action whose metadata is missing or unreadable.
    #[error(transparent)]
    Action(ActionError),
    /// A Docker action.
    #[error("`{action}` is a Docker action, which `run` can't run")]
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
    #[error("`after` names `{name}`, which has no setup")]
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
