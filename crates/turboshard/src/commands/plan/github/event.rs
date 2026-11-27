//! The event's payload, as far as the plan reads it.

use std::path::Path;

use serde::Deserialize;

use crate::actions::api::Branch;
use crate::environment::GitRef;

/// The parts of the event's payload the plan reads.
#[derive(Debug, Clone, Default, Deserialize)]
pub(in crate::commands::plan) struct EventFile {
    /// The repository, with its default branch.
    repository: Option<EventRepository>,
    /// A pull request, with its base.
    pull_request: Option<PullRequest>,
    /// A merge-queue entry, with its base.
    merge_group: Option<MergeGroup>,
}

/// A repository in the event.
#[derive(Debug, Clone, Deserialize)]
struct EventRepository {
    /// Its default branch.
    default_branch: Option<String>,
}

/// A pull request in the event.
#[derive(Debug, Clone, Deserialize)]
struct PullRequest {
    /// What it merges into.
    base: PullBase,
}

/// A pull request's target.
#[derive(Debug, Clone, Deserialize)]
struct PullBase {
    /// The target's commit.
    sha: String,
}

/// A merge-queue entry in the event.
#[derive(Debug, Clone, Deserialize)]
struct MergeGroup {
    /// The commit it queues onto.
    base_sha: String,
}

impl EventFile {
    /// Reads the event file; a missing or odd one says nothing.
    pub(in crate::commands::plan) fn read(path: Option<&Path>) -> Self {
        let text = path.and_then(|path| std::fs::read_to_string(path).ok());
        text.and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// The default branch, `main` when the event doesn't say.
    pub(in crate::commands::plan) fn default_branch(&self) -> Branch {
        let named = self
            .repository
            .as_ref()
            .and_then(|repository| repository.default_branch.clone());
        Branch(named.unwrap_or_else(|| "main".to_owned()))
    }

    /// The commit a pull request or queue entry is based on.
    pub(in crate::commands::plan) fn base(&self) -> Option<GitRef> {
        let pull = self.pull_request.as_ref().map(|pull| &pull.base.sha);
        let queued = self.merge_group.as_ref().map(|group| &group.base_sha);
        pull.or(queued).map(|sha| GitRef::from(sha.as_str()))
    }
}
