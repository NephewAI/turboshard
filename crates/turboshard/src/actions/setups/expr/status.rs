//! How the job is doing, for `success()` and friends.

use std::fmt;

/// How the shard or the steps so far are doing, for `success()` and friends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// Nothing has failed.
    Success,
    /// Something failed.
    Failure,
    /// The run was cancelled.
    Cancelled,
}

impl fmt::Display for Status {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Cancelled => "cancelled",
        })
    }
}
