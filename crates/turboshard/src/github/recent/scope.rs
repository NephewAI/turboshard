//! The types that say which recent runs to list and what each listed run is.

use camino::Utf8PathBuf;
use serde::Deserialize;
use std::fmt;

use turboshard_plan::{RunAttempt, RunId};

use crate::github::WorkflowRun;

/// # Finished Run Reference
///
/// A run and attempt whose `plan.json` the remote cache may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunRef {
    /// The run's id.
    pub run: RunId,
    /// The attempt that finished, counted from 1.
    pub attempt: RunAttempt,
}

impl From<&WorkflowRun> for RunRef {
    fn from(run: &WorkflowRun) -> Self {
        Self {
            run: run.id,
            attempt: run.attempt,
        }
    }
}

/// # Recent Run Tier
///
/// Which listing a recent run came from. The variants run from the most
/// accurate source of a plan to the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecentTier {
    /// The same workflow on the same pull request or pushed branch.
    ThisBranch,
    /// A push to the default branch.
    DefaultBranch,
    /// A merge queue entry.
    MergeQueue,
}

impl fmt::Display for RecentTier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ThisBranch => "this branch's run",
            Self::DefaultBranch => "the default branch's run",
            Self::MergeQueue => "a merge queue run",
        })
    }
}

/// # Recent Run
///
/// A finished run together with the tier that listed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecentRun {
    /// The listing the run came from.
    pub tier: RecentTier,
    /// The run and attempt.
    pub run: RunRef,
}

/// # Branch Event
///
/// The events whose runs belong to a branch, read from the `GITHUB_EVENT_NAME`
/// variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BranchEvent {
    /// A pull request, whose runs share its head branch.
    PullRequest,
    /// A push to a branch.
    Push,
}

impl BranchEvent {
    /// Gives the event's name as GitHub's run listing filters it.
    pub const fn to_event_name(self) -> &'static str {
        match self {
            Self::PullRequest => "pull_request",
            Self::Push => "push",
        }
    }
}

/// # Branch Runs
///
/// The event and branch that select the runs of the current pull request or
/// pushed branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchRuns {
    /// The event that started the runs.
    pub event: BranchEvent,
    /// The head branch of the pull request, or the pushed branch.
    pub branch: String,
}

/// # Recent Run Scope
///
/// What a lookup of recent runs asks about.
#[derive(Debug, Clone)]
pub struct RecentScope {
    /// The running workflow file, relative to the repository root.
    pub workflow: Utf8PathBuf,
    /// The repository's default branch.
    pub default_branch: String,
    /// The current pull request or pushed branch, or `None` when the event has
    /// none or it is the default branch, whose pushes are listed anyway.
    pub own: Option<BranchRuns>,
    /// The running run, which is never offered.
    pub current: RunId,
}
