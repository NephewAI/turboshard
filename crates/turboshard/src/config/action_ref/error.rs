//! Why a `uses` is neither a local action nor a pinned remote one.

use crate::config::text::ActionPath;

/// A `uses` that isn't a local action or a pinned remote one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionRefError {
    /// A Docker image.
    #[error(
        "`{given}` is a Docker action, which turboshard can't run; \
         use a composite or JavaScript action"
    )]
    Docker {
        /// What was written.
        given: ActionPath,
    },
    /// A path relative to the workspace.
    #[error(
        "`{given}` is a path, but local actions are written from the \
         repository root; write `$/{rest}`"
    )]
    Relative {
        /// What was written.
        given: ActionPath,
        /// The path without its dot.
        rest: ActionPath,
    },
    /// A local path that climbs out of the repository.
    #[error(
        "`{given}` leaves the repository; \
         write a path inside it, such as `$/.github/actions/x`"
    )]
    Escapes {
        /// What was written.
        given: ActionPath,
    },
    /// No `@`.
    #[error(
        "`{given}` has no `@<sha>`; \
         pin the action to a full 40-digit commit SHA"
    )]
    Unpinned {
        /// What was written.
        given: ActionPath,
    },
    /// A ref that isn't a SHA.
    #[error(
        "`{given}` is pinned to `{pin}`, not a full 40-digit commit SHA; \
         a tag or branch can move"
    )]
    NotASha {
        /// What was written.
        given: ActionPath,
        /// What follows the `@`.
        pin: ActionPath,
    },
    /// Not `owner/repo`.
    #[error("`{given}` isn't `$/path` or `owner/repo[/path]@<sha>`")]
    Shape {
        /// What was written.
        given: ActionPath,
    },
}
