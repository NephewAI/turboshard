//! Why `uses` text isn't an action `run` can run.

use super::StepId;

/// Why `uses` text isn't an action this runner can run from the config.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionRefError {
    /// A `docker://` image.
    #[error("`{text}` is a Docker action, which `run` can't run")]
    Docker {
        /// The `uses` text.
        text: StepId,
    },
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
    /// Not `$/dir` or `owner/repo[/dir]@sha`.
    #[error("`{text}` isn't `$/dir` or `owner/repo/dir@sha`")]
    Malformed {
        /// The `uses` text.
        text: StepId,
    },
    /// An owner or repository GitHub can't have, such as `..`.
    #[error("`{text}` names an owner or repository GitHub can't have")]
    BadName {
        /// The `uses` text.
        text: StepId,
    },
    /// A path that leaves the repository.
    #[error("`{text}` leaves the repository")]
    Escapes {
        /// The `uses` text.
        text: StepId,
    },
}
