//! How a run ended.

use super::{CaseError, checkout::RunOutcome};
use crate::commands::RunError;

/// How a shard's run ended, by whether its tasks passed.
pub(crate) struct ShardOutcome;

impl ShardOutcome {
    /// Whether the shard passed; any error but a failed shard is the case's.
    pub(crate) fn into_passed(ran: RunOutcome) -> Result<bool, CaseError> {
        let failed = RunError::ShardFailed.to_string();
        ran.map(|()| true).or_else(|report| {
            (report.to_string() == failed)
                .then_some(false)
                .ok_or_else(|| CaseError::Command(format!("{report:?}")))
        })
    }
}
