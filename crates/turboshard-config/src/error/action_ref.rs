//! The error type that explains why a `uses` value is neither a local action
//! nor a pinned remote action.

/// # Action Reference Error
///
/// The reasons a `uses` value is neither a local `$/path` action nor a remote
/// action pinned to a commit SHA.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionRefError {
    /// The value names a Docker image, which turboshard cannot run.
    #[error(
        "`{given}` is a Docker action, which turboshard can't run; \
         use a composite or JavaScript action"
    )]
    Docker {
        /// The value as the file wrote it.
        given: String,
    },
    /// The value is a path relative to the workspace instead of the repository
    /// root.
    #[error(
        "`{given}` is a path, but local actions are written from the \
         repository root; write `$/{rest}`"
    )]
    Relative {
        /// The value as the file wrote it.
        given: String,
        /// The path without its dot.
        rest: String,
    },
    /// The value is a remote action path that climbs out of its repository.
    #[error(
        "`{given}` leaves the repository; \
         write a path inside it, such as `$/.github/actions/x`"
    )]
    Escapes {
        /// The value as the file wrote it.
        given: String,
    },
    /// The value has no `@` and so no pin.
    #[error(
        "`{given}` has no `@<sha>`; \
         pin the action to a full 40-digit commit SHA"
    )]
    Unpinned {
        /// The value as the file wrote it.
        given: String,
    },
    /// The value is pinned to a ref that is not a full commit SHA.
    #[error(
        "`{given}` is pinned to `{pin}`, not a full 40-digit commit SHA; \
         a tag or branch can move"
    )]
    NotASha {
        /// The value as the file wrote it.
        given: String,
        /// What follows the `@`.
        pin: String,
    },
    /// The value does not have the form `owner/repo`.
    #[error("`{given}` isn't `$/path` or `owner/repo[/path]@<sha>`")]
    Shape {
        /// The value as the file wrote it.
        given: String,
    },
}
