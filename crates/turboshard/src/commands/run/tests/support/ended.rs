//! How a run ended.

use super::{CaseError, checkout::Ran};
use crate::commands::RunError;

/// How a shard's run ended, by whether its tasks passed.
pub(crate) struct ShardEnded;

impl ShardEnded {
    /// Whether the shard passed; any error but a failed shard is the case's.
    pub(crate) fn passed(ran: Ran) -> Result<bool, CaseError> {
        let failed = RunError::ShardFailed.to_string();
        ran.map(|()| true)
            .or_else(|report| match report.to_string() {
                said if said == failed => Ok(false),
                _ => Err(CaseError::Command(format!("{report:?}"))),
            })
    }
}
