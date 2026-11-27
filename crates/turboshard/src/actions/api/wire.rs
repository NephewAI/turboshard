//! The JSON of GitHub's answers that octocrab's models do not cover.

use chrono::{DateTime, Utc};
use octocrab::models::actions::SelfHostedRunner;
use octocrab::models::{RunId, RunnerGroupId};
use serde::Deserialize;

use super::RepoSlug;

/// A page of self-hosted runners.
#[derive(Debug, Deserialize)]
pub(super) struct Runners {
    /// How many runners the list holds.
    pub(super) total_count: u64,
    /// This page's runners.
    pub(super) runners: Vec<SelfHostedRunner>,
}

/// A runner group, as far as a lookup by name needs.
#[derive(Debug, Deserialize)]
pub(super) struct Group {
    /// The group's number.
    pub(super) id: RunnerGroupId,
    /// The group's name.
    pub(super) name: String,
    /// Whether an enterprise shares it with the organization.
    #[serde(default)]
    pub(super) inherited: bool,
}

/// A page of runner groups.
#[derive(Debug, Deserialize)]
pub(super) struct Groups {
    /// How many groups the organization has.
    pub(super) total_count: u64,
    /// This page's groups.
    pub(super) runner_groups: Vec<Group>,
}

/// The repository a run's code came from.
#[derive(Debug, Deserialize)]
pub(super) struct HeadRepository {
    /// Its `owner/name`.
    pub(super) full_name: String,
}

/// A workflow run, with the attempt and head repository octocrab's model lacks.
#[derive(Debug, Deserialize)]
pub(super) struct Listed {
    /// The run's number.
    pub(super) id: RunId,
    /// Which attempt, absent on old runs.
    pub(super) run_attempt: Option<u32>,
    /// Where it is in its life.
    pub(super) status: Option<String>,
    /// The event that started it.
    pub(super) event: String,
    /// The branch it ran on.
    pub(super) head_branch: Option<String>,
    /// Where its code came from; null once a fork is deleted.
    pub(super) head_repository: Option<HeadRepository>,
    /// When it last changed.
    pub(super) updated_at: DateTime<Utc>,
}

impl Listed {
    /// Whether the run's code came from `repo` itself, not a fork.
    pub(super) fn is_from(&self, repo: &RepoSlug) -> bool {
        self.head_repository.as_ref().is_some_and(|head| {
            head.full_name.eq_ignore_ascii_case(&repo.to_string())
        })
    }
}

/// A page of workflow runs.
#[derive(Debug, Deserialize)]
pub(super) struct Runs {
    /// How many runs match.
    pub(super) total_count: u64,
    /// This page's runs.
    pub(super) workflow_runs: Vec<Listed>,
}
