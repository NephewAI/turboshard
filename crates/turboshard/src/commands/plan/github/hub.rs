//! The GitHub client together with the repository and workflow facts the plan
//! needs.

use super::event_file::EventFile;
use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;
use crate::github::recent::RunRef;
use camino::Utf8PathBuf;
use eyre::eyre;
use std::time::Duration;
use turboshard_turbo::RunKey;

/// A GitHub client bound to one repository and the workflow file that is
/// running.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct WorkflowHub {
    /// The REST client, signed in with the `github-token` input.
    pub(in crate::commands::plan) client: GitHubClient,
    /// The path of the running workflow file, relative to the repository root.
    pub(in crate::commands::plan) workflow: Utf8PathBuf,
    /// The default branch, from which recent plans are looked up.
    pub(in crate::commands::plan) default_branch: String,
    /// The repository as `owner/name`, used in plan cache keys.
    pub(in crate::commands::plan) repository: String,
    /// How long a plan polls for the plan of a run that a hook deferred to;
    /// zero reads it once.
    pub(in crate::commands::plan) defer_wait: Duration,
}

impl WorkflowHub {
    /// Builds the hub from the run variables and the event file, failing when
    /// the workflow is not in this repository.
    pub(in crate::commands::plan) fn connect_to_github(
        environment: &ProcessEnvironment,
        event: &EventFile,
        defer_wait: Duration,
    ) -> eyre::Result<Self> {
        let run = &environment.guaranteed;
        let client = GitHubClient::try_from(environment)?;
        let repository = run.repository.clone();
        let workflow = Self::workflow_path(&run.workflow_ref, &repository)
            .ok_or_else(|| {
                eyre!("GITHUB_WORKFLOW_REF is no workflow of this repo")
            })?;
        Ok(Self {
            client,
            workflow,
            default_branch: event.default_branch(),
            repository,
            defer_wait,
        })
    }

    /// Extracts the workflow file path from a `owner/repo/path@ref` reference,
    /// or `None` for another repository.
    pub(in crate::commands::plan) fn workflow_path(
        given: &str,
        repository: &str,
    ) -> Option<Utf8PathBuf> {
        let text = given;
        let (path, _) = text.split_once('@').unwrap_or((text, ""));
        let path = path.strip_prefix(&format!("{repository}/"))?;
        Some(Utf8PathBuf::from(path))
    }

    /// Builds the cache key under which the plan of the given run attempt is
    /// stored.
    pub(in crate::commands::plan) fn plan_key(&self, run: RunRef) -> RunKey {
        RunKey {
            repository: self.repository.clone(),
            run: run.run,
            attempt: run.attempt,
        }
    }
}
