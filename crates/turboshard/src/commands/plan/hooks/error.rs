//! The reasons that a plan hook stops the plan.

use turboshard_plan::RunId;
use turboshard_setups::FailedSetupError;

/// # Plan Hook Error
///
/// Why the plan stops because of its hooks: a hook asked for it, a hook step
/// failed, or the outputs of the hooks contradict each other or the plan.
#[derive(Debug, thiserror::Error)]
pub(in crate::commands::plan) enum HookError {
    /// A hook wrote `fail=<reason>`.
    #[error("{0}")]
    Failed(String),
    /// A step of a hook failed.
    #[error("plan hook `{}` failed: {}", .0.capability, .0.reason)]
    Step(FailedSetupError),
    /// A hook wrote an output that the plan sets itself.
    #[error(
        "`{0}` is an output of the plan, so a plan hook can't write it; \
         give the output another name"
    )]
    Reserved(String),
    /// A hook wrote a `defer-to` that is no run id.
    #[error("the plan hook output `defer-to` is `{0}`, which is no run id")]
    NotARunId(String),
    /// A hook and the `defer-to` input name different runs.
    #[error(
        "a plan hook defers to run {} but the `defer-to` input names run {}; \
         set one of them, or the same run",
        .hook.0, .input.0
    )]
    Conflict {
        /// The run that the hook wrote.
        hook: RunId,
        /// The run that the input names.
        input: RunId,
    },
}
