//! What GitHub's answers hold, as the rest of turboshard reads them.

use std::convert::Infallible;
use std::str::FromStr;

use bytes::Bytes;
use chrono::{DateTime, Utc};
use octocrab::models::actions::SelfHostedRunner;

use super::error::GitHubError;
use super::ids::{
    Branch, EventName, NewestRuns, RunAttempt, RunId, RunnerLabel, RunnerName,
    WorkflowPath,
};
use super::wire;

/// Whether a runner is connected to GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Connected, so it can take a job.
    Online,
    /// Not connected.
    Offline,
}

impl FromStr for Presence {
    type Err = Infallible;

    fn from_str(status: &str) -> Result<Self, Infallible> {
        Ok(match status {
            "online" => Self::Online,
            _ => Self::Offline,
        })
    }
}

/// Whether a runner has a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    /// Waiting for a job.
    Idle,
    /// Running a job.
    Busy,
}

impl From<bool> for Activity {
    fn from(busy: bool) -> Self {
        if busy { Self::Busy } else { Self::Idle }
    }
}

/// What a probe learns of one runner: whether it is free, and what it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerState {
    /// Connected or not.
    pub presence: Presence,
    /// Running a job or not.
    pub activity: Activity,
    /// Every label the runner carries, the built-in ones included.
    pub labels: Vec<RunnerLabel>,
}

/// A self-hosted runner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runner {
    /// The name it registered under.
    pub name: RunnerName,
    /// Whether it is free, and its labels.
    pub state: RunnerState,
}

impl From<SelfHostedRunner> for Runner {
    fn from(runner: SelfHostedRunner) -> Self {
        let presence = runner.status.parse().unwrap_or(Presence::Offline);
        Self {
            name: RunnerName(runner.name),
            state: RunnerState {
                presence,
                activity: Activity::from(runner.busy),
                labels: runner
                    .labels
                    .into_iter()
                    .map(|label| RunnerLabel(label.name))
                    .collect(),
            },
        }
    }
}

/// Where a workflow run is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// A status this version does not know.
    Other,
}

impl FromStr for RunStatus {
    type Err = Infallible;

    fn from_str(status: &str) -> Result<Self, Infallible> {
        Ok(match status {
            "queued" => Self::Queued,
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "waiting" => Self::Waiting,
            "requested" => Self::Requested,
            "pending" => Self::Pending,
            _ => Self::Other,
        })
    }
}

impl RunStatus {
    /// The listing filter for this status; `Other` filters nothing.
    pub(super) fn filter(self) -> Option<&'static str> {
        match self {
            Self::Queued => Some("queued"),
            Self::InProgress => Some("in_progress"),
            Self::Completed => Some("completed"),
            Self::Waiting => Some("waiting"),
            Self::Requested => Some("requested"),
            Self::Pending => Some("pending"),
            Self::Other => None,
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
    /// Where it is in its life.
    pub status: RunStatus,
    /// The event that started it.
    pub event: EventName,
    /// The branch it ran on, when it has one.
    pub branch: Option<Branch>,
    /// The workflow file it runs.
    pub workflow: WorkflowPath,
    /// When it last changed.
    pub updated_at: UpdatedAt,
}

impl TryFrom<wire::Listed> for WorkflowRun {
    type Error = GitHubError;

    fn try_from(run: wire::Listed) -> Result<Self, GitHubError> {
        let attempt = run.run_attempt.unwrap_or(1);
        Ok(Self {
            id: RunId(run.id.into_inner()),
            attempt: RunAttempt(attempt),
            status: run
                .status
                .as_deref()
                .and_then(|status| status.parse().ok())
                .unwrap_or(RunStatus::Other),
            event: EventName(run.event),
            branch: run.head_branch.map(Branch),
            workflow: run.path.parse().unwrap_or_default(),
            updated_at: UpdatedAt(run.updated_at),
        })
    }
}

/// Which workflow runs to list, narrowed one filter at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunQuery {
    /// Only runs of this workflow file.
    pub workflow: WorkflowPath,
    /// Only runs on this branch.
    pub branch: Option<Branch>,
    /// Only runs an event started.
    pub event: Option<EventName>,
    /// Only runs in this status.
    pub status: Option<RunStatus>,
    /// Stop paging once this many runs of the workflow are in hand.
    pub newest: Option<NewestRuns>,
}

impl RunQuery {
    /// Every run of a workflow file.
    #[must_use]
    pub fn new(workflow: WorkflowPath) -> Self {
        Self {
            workflow,
            branch: None,
            event: None,
            status: None,
            newest: None,
        }
    }

    /// Narrows to a branch.
    #[must_use]
    pub fn on_branch(self, branch: Branch) -> Self {
        Self {
            branch: Some(branch),
            ..self
        }
    }

    /// Narrows to an event.
    #[must_use]
    pub fn from_event(self, event: EventName) -> Self {
        Self {
            event: Some(event),
            ..self
        }
    }

    /// Narrows to a status.
    #[must_use]
    pub fn in_status(self, status: RunStatus) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Stops paging once enough runs are in hand.
    #[must_use]
    pub fn at_least(self, newest: NewestRuns) -> Self {
        Self {
            newest: Some(newest),
            ..self
        }
    }
}

/// A repository's archive at a commit, as a zip file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zipball(pub Bytes);

impl RunQuery {
    /// The runs of the query's workflow among those GitHub listed.
    pub(super) fn keep(
        &self,
        listed: Vec<wire::Listed>,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let runs: Result<Vec<_>, _> =
            listed.into_iter().map(WorkflowRun::try_from).collect();
        Ok(runs?
            .into_iter()
            .filter(|run| run.workflow == self.workflow)
            .collect())
    }
}
