//! The JSON shapes of GitHub's answers that octocrab's models do not cover.

use jiff::Timestamp;
use octocrab::models::{JobId, RunId, RunnerGroupId};
use serde::Deserialize;

use super::RepoSlug;

/// A workflow run, with only the fields that tell whether it is unfinished.
#[derive(Debug, Deserialize)]
pub(super) struct WireOpenRun {
    /// The run's id.
    pub(super) id: RunId,
    /// How far the run is, which is null on some runs that have just begun.
    pub(super) status: Option<String>,
}

/// One page of a workflow's runs.
#[derive(Debug, Deserialize)]
pub(super) struct WireOpenRuns {
    /// The runs on this page.
    pub(super) workflow_runs: Vec<WireOpenRun>,
}

/// A job of a run, with only the fields that tell what it waits for.
#[derive(Debug, Deserialize)]
pub(super) struct WireJob {
    /// The job's id.
    pub(super) id: JobId,
    /// How far the job is, such as `queued`.
    pub(super) status: String,
    /// The labels that the job asks its runner for.
    pub(super) labels: Vec<String>,
}

/// A runner group, with only the fields that a lookup by name needs.
#[derive(Debug, Deserialize)]
pub(super) struct WireGroup {
    /// The group's id.
    pub(super) id: RunnerGroupId,
    /// The group's name.
    pub(super) name: String,
    /// Whether an enterprise shares the group with the organization.
    #[serde(default)]
    pub(super) inherited: bool,
}

/// One page of runner groups.
#[derive(Debug, Deserialize)]
pub(super) struct WireGroups {
    /// How many runner groups the organization has in all.
    pub(super) total_count: u64,
    /// The runner groups on this page.
    pub(super) runner_groups: Vec<WireGroup>,
}

/// The repository that a run's code came from.
#[derive(Debug, Deserialize)]
pub(super) struct HeadRepository {
    /// The repository's `owner/name`.
    pub(super) full_name: String,
}

/// A workflow run with the attempt and head repository that octocrab's model
/// lacks.
#[derive(Debug, Deserialize)]
pub(super) struct WireListing {
    /// The run's id.
    pub(super) id: RunId,
    /// Which attempt this is, which is absent on old runs.
    pub(super) run_attempt: Option<u32>,
    /// The repository that the run's code came from, which is null once a fork
    /// is deleted.
    pub(super) head_repository: Option<HeadRepository>,
    /// When the run last changed.
    pub(super) updated_at: Timestamp,
}

impl WireListing {
    /// Tells whether the run's code came from `repo` itself and not from a
    /// fork.
    pub(super) fn is_from(&self, repo: &RepoSlug) -> bool {
        self.head_repository.as_ref().is_some_and(|head| {
            head.full_name.eq_ignore_ascii_case(&repo.to_string())
        })
    }
}
