//! The error type for runs that the gate cannot judge or that it judged a
//! failure.

use super::verdict::GateVerdict;

/// # Gate Error
///
/// The reasons the `gate` command stops without a passing verdict.
#[derive(Debug, thiserror::Error)]
pub enum GateError {
    /// None of the `results`, `pass` and `fail` inputs is set.
    #[error(
        "the gate has nothing to judge: set \
         `results: ${{{{ toJSON(needs.*.result) }}}}` and \
         `plan-result: ${{{{ needs.plan.result }}}}`, or `pass` or `fail`"
    )]
    NothingToJudge,
    /// The `results` input is set but `plan-result` is not.
    #[error(
        "`results` needs \
         `plan-result: ${{{{ needs.<plan job>.result }}}}` beside it"
    )]
    NoPlanResult,
    /// The gate judged the run a failure and carries the verdict that says why.
    #[error("the gate failed: {0}")]
    Failed(GateVerdict),
}
