//! Something the gate can't judge.

use super::gate_verdict::GateVerdict;
use crate::commands::run::RunError;

/// Something the gate can't judge.
#[derive(Debug, thiserror::Error)]
pub enum GateError {
    /// Neither `results` nor `pass` nor `fail` is set.
    #[error(
        "the gate has nothing to judge: set \\
         `results: ${{{{ toJSON(needs.*.result) }}}}` and \\
         `plan-result: ${{{{ needs.plan.result }}}}`, or `pass` or `fail`"
    )]
    NothingToJudge,
    /// `results` is set without `plan-result`.
    #[error(
        "`results` needs \\
         `plan-result: ${{{{ needs.<plan job>.result }}}}` beside it"
    )]
    NoPlanResult,
    /// The gate judged the run a failure.
    #[error("the gate failed: {0}")]
    Failed(GateVerdict),
    /// A newer run couldn't be looked up.
    #[error(transparent)]
    Lookup(#[from] RunError),
}
