//! The event payload file that the runner writes, read for the fields the plan
//! needs.

use std::path::Path;

use serde_json::Value;

use crate::github::PullNumber;
use crate::github::recent::{BranchEvent, BranchRuns};

/// The runs of the change that the current run is about.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) enum OwnRuns {
    /// Runs on a branch that the event names.
    Branch(BranchRuns),
    /// Runs on the branch of the pull request that a merge queue entry wants to
    /// merge, which only GitHub tells.
    Queued(PullNumber),
}

/// The JSON payload of the triggering event, read for the default branch and
/// the base commit.
#[derive(Debug, Clone, Default)]
pub(in crate::commands::plan) struct EventFile(Value);

impl EventFile {
    /// Reads the event file at `path`; a missing or malformed file gives an
    /// empty payload.
    pub(in crate::commands::plan) fn read_event_file(
        path: Option<&Path>,
    ) -> Self {
        let text = path.and_then(|path| std::fs::read_to_string(path).ok());
        text.and_then(|text| serde_json::from_str(&text).ok())
            .map(Self)
            .unwrap_or_default()
    }

    /// Finds the string at the JSON pointer in the payload, or `None` when it
    /// is absent or not a string.
    fn find_text(&self, pointer: &str) -> Option<String> {
        let found = self.0.pointer(pointer);
        found.and_then(Value::as_str).map(str::to_owned)
    }

    /// Gives the repository's default branch, or `main` when the event does not
    /// say.
    pub(in crate::commands::plan) fn default_branch(&self) -> String {
        self.find_text("/repository/default_branch")
            .unwrap_or_else(|| "main".to_owned())
    }

    /// Gives the runs that come first: those of the queued pull request or of
    /// the event's branch. Pushes and manual runs on the default branch give
    /// `None`, and so do other events.
    pub(in crate::commands::plan) fn own_runs(
        &self,
        event_name: &str,
        ref_name: &str,
    ) -> Option<OwnRuns> {
        let branch = self.own_branch(event_name, ref_name).filter(|own| {
            own.event == BranchEvent::PullRequest
                || own.branch != self.default_branch()
        });
        let queued = self.queued_pull().map(OwnRuns::Queued);
        queued.or_else(|| branch.map(OwnRuns::Branch))
    }

    /// Gives the pull request's head branch, or the `ref_name` of a push or
    /// manual run. Other events give `None`.
    fn own_branch(
        &self,
        event_name: &str,
        ref_name: &str,
    ) -> Option<BranchRuns> {
        let event = BranchEvent::from_event_name(event_name)?;
        let branch = match event {
            BranchEvent::PullRequest => {
                self.find_text("/pull_request/head/ref")
            }
            BranchEvent::Push | BranchEvent::WorkflowDispatch => {
                Some(ref_name.to_owned())
            }
        };
        branch.map(|branch| BranchRuns { event, branch })
    }

    /// Gives the pull request of a merge queue entry, or `None` for other
    /// events.
    fn queued_pull(&self) -> Option<PullNumber> {
        let branch = self.find_text("/merge_group/head_ref")?;
        PullNumber::from_queue_branch(&branch)
    }

    /// Gives the base commit of a pull request or merge queue entry, or `None`
    /// for other events.
    pub(in crate::commands::plan) fn base_commit(&self) -> Option<String> {
        self.find_text("/pull_request/base/sha")
            .or_else(|| self.find_text("/merge_group/base_sha"))
    }
}
