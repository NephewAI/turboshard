//! GitHub for one repository and workflow.

use super::event_file::EventFile;
use crate::actions::api::GitHubClient;
use crate::actions::api::recent::RunRef;
use crate::commands::MissingRunVariableError;
use crate::environment::ProcessEnvironment;
use camino::Utf8PathBuf;
use eyre::eyre;
use turboshard_turbo::cache::RunKey;

/// GitHub, for one repository and workflow.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct WorkflowHub {
    /// The REST client, signed in with the run's token.
    pub(in crate::commands::plan) client: GitHubClient,
    /// The workflow file that is running.
    pub(in crate::commands::plan) workflow: Utf8PathBuf,
    /// The default branch, where recent plans come from.
    pub(in crate::commands::plan) default_branch: String,
    /// The repository, for plan keys.
    pub(in crate::commands::plan) repository: String,
}

impl WorkflowHub {
    /// A client for the run's repository, from the environment and the event.
    pub(in crate::commands::plan) fn connect_to_github(
        environment: &ProcessEnvironment,
        event: &EventFile,
    ) -> eyre::Result<Self> {
        let run = &environment.run;
        let client = GitHubClient::try_from(environment)?;
        let repository = run.repository.clone();
        let repository =
            repository.ok_or(MissingRunVariableError("GITHUB_REPOSITORY"))?;
        let workflow = run
            .workflow_ref
            .as_ref()
            .and_then(|given| Self::workflow_path(given, &repository))
            .ok_or_else(|| {
                eyre!("GITHUB_WORKFLOW_REF doesn't name a workflow of this repository")
            })?;
        Ok(Self {
            client,
            workflow,
            default_branch: event.default_branch(),
            repository,
        })
    }

    /// The workflow file of `owner/repo/path@ref`.
    pub(in crate::commands::plan) fn workflow_path(
        given: &str,
        repository: &str,
    ) -> Option<Utf8PathBuf> {
        let text = given;
        let (path, _) = text.split_once('@').unwrap_or((text, ""));
        let path = path.strip_prefix(&format!("{repository}/"))?;
        Some(Utf8PathBuf::from(path))
    }

    /// The key a run attempt's plan is stored under.
    pub(in crate::commands::plan) fn plan_key(&self, run: RunRef) -> RunKey {
        RunKey {
            repository: self.repository.clone(),
            run: run.run,
            attempt: run.attempt,
        }
    }
}
