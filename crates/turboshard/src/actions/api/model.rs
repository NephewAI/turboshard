//! What GitHub's answers hold, as the rest of turboshard reads them.

use bytes::Bytes;
use chrono::{DateTime, Utc};
use octocrab::models::actions::SelfHostedRunner;

use super::ids::{
    Branch, EventName, NewestRuns, RepoSlug, RunAttempt, RunId, RunnerLabel,
    RunnerName, WorkflowPath,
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

impl Presence {
    /// Every presence.
    const ALL: [Self; 2] = [Self::Online, Self::Offline];

    /// The word GitHub uses for it.
    fn name(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Offline => "offline",
        }
    }
}

impl From<&str> for Presence {
    fn from(status: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|known| known.name() == status)
            .unwrap_or(Self::Offline)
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
        let presence = Presence::from(runner.status.as_str());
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
    pub(super) fn named(status: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.filter() == status)
    }

    /// The listing filter for this status.
    pub(super) fn filter(self) -> &'static str {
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
    pub event: EventName,
    /// The branch it ran on, when it has one.
    pub branch: Option<Branch>,
    /// The repository its code came from, which differs for a fork.
    pub head_repository: Option<RepoSlug>,
    /// When it last changed.
    pub updated_at: UpdatedAt,
}

impl From<wire::Listed> for WorkflowRun {
    fn from(run: wire::Listed) -> Self {
        Self {
            id: RunId(run.id.into_inner()),
            attempt: RunAttempt(run.run_attempt.unwrap_or(1)),
            status: run.status.as_deref().and_then(RunStatus::named),
            event: EventName(run.event),
            branch: run.head_branch.map(Branch),
            head_repository: run
                .head_repository
                .and_then(|head| head.full_name.parse().ok()),
            updated_at: UpdatedAt(run.updated_at),
        }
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
