//! Why `uses` text isn't an action `run` can run.

use super::StepId;
use crate::environment::Reason;

/// Why `uses` text isn't an action this runner can run from the config.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionRefError {
    /// A remote action with no `@ref`.
    #[error("`{text}` has no `@<sha>`: pin it to a full commit SHA")]
    NoRef {
        /// The `uses` text.
        text: StepId,
    },
    /// A remote action pinned to a tag or branch.
    #[error("`{text}` isn't pinned to a full 40-digit commit SHA")]
    NotPinned {
        /// The `uses` text.
        text: StepId,
    },
    /// A Docker image, a malformed name or a path out of the repository.
    #[error("`{text}` {reason}")]
    Invalid {
        /// The `uses` text.
        text: StepId,
        /// What is wrong with it.
        reason: Reason,
    },
}
