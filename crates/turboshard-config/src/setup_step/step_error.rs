//! Why a step is neither a `uses` nor a `run`, or has a key that does not fit.

/// A step with both or neither of `uses` and `run`, or a key its kind lacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StepError {
    /// Neither.
    #[error("a step has neither `uses` nor `run`; give it one")]
    NeitherUsesNorRun,
    /// Both.
    #[error("a step has both `uses` and `run`; a step is one or the other")]
    BothUsesAndRun,
    /// `with` on a script.
    #[error(
        "`with` belongs to a `uses` step; put the values in `env` or remove it"
    )]
    WithOnRun,
    /// `shell` on an action.
    #[error("`shell` belongs to a `run` step; remove it")]
    ShellOnUses,
}
