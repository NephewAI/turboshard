//! The types that say which recent runs to list and what each listed run is.

use camino::Utf8PathBuf;
use serde::Deserialize;
use serde::de::value::{self, StrDeserializer};
use std::fmt;

use turboshard_plan::{RunAttempt, RunId};

use crate::github::{NewestRuns, RunQuery, WorkflowRun};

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
    /// The same workflow on the same pull request or pushed branch, or on the
    /// pull request that a merge queue entry wants to merge.
    ThisBranch,
    /// The base branch of the current pull request, when it is not the default
    /// branch.
    BaseBranch,
    /// A push to the default branch.
    DefaultBranch,
    /// A merge queue entry.
    MergeQueue,
}

impl fmt::Display for RecentTier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ThisBranch => "this branch's run",
            Self::BaseBranch => "the base branch's run",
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
    /// A manual run on a branch.
    WorkflowDispatch,
}

impl BranchEvent {
    /// Reads a `GITHUB_EVENT_NAME`, or gives `None` for an event whose runs
    /// belong to no branch.
    pub fn from_event_name(name: &str) -> Option<Self> {
        let name = StrDeserializer::<value::Error>::new(name);
        Self::deserialize(name).ok()
    }

    /// Gives the event that GitHub's run listing filters by, or `None` for a
    /// manual run, which learns from every run of its branch.
    pub const fn to_event_filter(self) -> Option<&'static str> {
        match self {
            Self::PullRequest => Some("pull_request"),
            Self::Push => Some("push"),
            Self::WorkflowDispatch => None,
        }
    }
}

/// # Branch Runs
///
/// The event and branch that select the runs of the current pull request,
/// pushed branch or manual run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchRuns {
    /// The event that started the current run.
    pub event: BranchEvent,
    /// The head branch of the pull request, or the branch of the push or manual
    /// run.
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
    /// The branch of the current pull request, queued pull request, push or
    /// manual run, or `None` when the event has none or it is the default
    /// branch, whose pushes are listed anyway.
    pub own: Option<BranchRuns>,
    /// The base branch of the current pull request, from `GITHUB_BASE_REF`, or
    /// `None` on other events and when it is the default branch, which is its
    /// own tier. Its runs of any event are listed.
    pub base: Option<String>,
    /// The running run, which is never offered.
    pub current: RunId,
}

/// How many recent runs each listing offers, because the newest may have
/// failed early.
const OFFERED: NewestRuns = NewestRuns(3);

/// The query of each tier, in tier order; `None` where the tier has none.
type TierQueries = [(RecentTier, Option<RunQuery>); 4];

impl RecentScope {
    /// Builds the completed-runs query of each tier, in tier order, with
    /// `None` for a tier that has no query in this scope.
    pub(super) fn build_queries(&self) -> TierQueries {
        let query = |branch: Option<&String>, event: Option<&str>| RunQuery {
            workflow: self.workflow.clone(),
            branch: branch.cloned(),
            event: event.map(str::to_owned),
            status: Some("completed".to_owned()),
            newest: Some(OFFERED),
        };
        let own = self
            .own
            .as_ref()
            .map(|own| query(Some(&own.branch), own.event.to_event_filter()));
        [
            (RecentTier::ThisBranch, own),
            (
                RecentTier::BaseBranch,
                self.base.as_ref().map(|base| query(Some(base), None)),
            ),
            (
                RecentTier::DefaultBranch,
                Some(query(Some(&self.default_branch), Some("push"))),
            ),
            (
                RecentTier::MergeQueue,
                Some(query(None, Some("merge_group"))),
            ),
        ]
    }
}
