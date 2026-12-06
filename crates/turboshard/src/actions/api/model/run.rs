//! A workflow run, as GitHub lists it.

use bolero_generator::TypeGenerator;
use chrono::{DateTime, Utc};
use turboshard_plan::{RunAttempt, RunId};

use crate::actions::api::RepoSlug;
use crate::actions::api::wire;

/// Where a workflow run is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunStatus {
    /// Waiting for a runner.
    Queued,
    /// Running.
    InProgress,
    /// Finished, whatever its conclusion.
    Completed,
    /// Waiting on an approval or a concurrency slot.
    Waiting,
    /// Asked for but not yet queued.
    Requested,
    /// Not started yet.
    Pending,
}

impl RunStatus {
    /// Every status, in the order GitHub lists them.
    const ALL: [Self; 6] = [
        Self::Queued,
        Self::InProgress,
        Self::Completed,
        Self::Waiting,
        Self::Requested,
        Self::Pending,
    ];

    /// The status GitHub names, if this version knows it.
    pub(in crate::actions::api) fn find_by_filter(
        status: &str,
    ) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|known| known.filter_text() == status)
    }

    /// The listing filter for this status.
    pub(in crate::actions::api) fn filter_text(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Waiting => "waiting",
            Self::Requested => "requested",
            Self::Pending => "pending",
        }
    }
}

/// When a workflow run last changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct UpdatedAt(pub DateTime<Utc>);

/// One attempt of a workflow run, as GitHub lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowRun {
    /// The run's number.
    pub id: RunId,
    /// Which attempt this is.
    pub attempt: RunAttempt,
    /// Where it is in its life, when this version knows the status.
    pub status: Option<RunStatus>,
    /// The event that started it.
    pub event: String,
    /// The branch it ran on, when it has one.
    pub branch: Option<String>,
    /// The repository its code came from, which differs for a fork.
    pub head_repository: Option<RepoSlug>,
    /// When it last changed.
    pub updated_at: UpdatedAt,
}

impl From<wire::WireListing> for WorkflowRun {
    fn from(run: wire::WireListing) -> Self {
        Self {
            id: RunId(run.id.into_inner()),
            attempt: RunAttempt(run.run_attempt.unwrap_or(1)),
            status: run.status.as_deref().and_then(RunStatus::find_by_filter),
            event: run.event,
            branch: run.head_branch,
            head_repository: run
                .head_repository
                .and_then(|head| head.full_name.parse().ok()),
            updated_at: UpdatedAt(run.updated_at),
        }
    }
}

#[cfg(test)]
mod tests;
