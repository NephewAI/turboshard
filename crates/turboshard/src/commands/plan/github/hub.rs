//! GitHub for one repository and workflow.

use super::event::EventFile;
use super::unavailable::Unavailable;
use crate::actions::api::recent::RunRef;
use crate::actions::api::{
    ApiUrl, Branch, GitHub, RepoSlug, Token, WorkflowPath,
};
use crate::environment::{Environment, Repository, WorkflowRef};
use crate::turbo::cache::RunKey;

/// GitHub, for one repository and workflow.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct Hub {
    /// The REST client, signed in with the run's token.
    pub(in crate::commands::plan) client: GitHub,
    /// The workflow file that is running.
    pub(in crate::commands::plan) workflow: WorkflowPath,
    /// The default branch, where recent plans come from.
    pub(in crate::commands::plan) default_branch: Branch,
    /// The repository, for plan keys.
    pub(in crate::commands::plan) repository: Repository,
}

impl Hub {
    /// A client for the run's repository, from the environment and the event.
    pub(in crate::commands::plan) fn connect(
        environment: &Environment,
        event: &EventFile,
    ) -> Result<Self, Unavailable> {
        let run = &environment.run;
        let repository =
            run.repository.clone().ok_or(Unavailable::NoRepository)?;
        let slug: RepoSlug = repository.as_ref().parse()?;
        let url = run.api_url.as_ref().ok_or(Unavailable::NoApiUrl)?;
        let url: ApiUrl = url.as_ref().parse()?;
        let token = environment.github_token();
        let token = token.map(|token| token.as_ref().to_owned());
        let client = GitHub::new(&url, slug, Token(token.unwrap_or_default()))?;
        let workflow = run
            .workflow_ref
            .as_ref()
            .and_then(|given| Self::workflow_path(given, &repository))
            .ok_or(Unavailable::NoWorkflow)?;
        Ok(Self {
            client,
            workflow,
            default_branch: event.default_branch(),
            repository,
        })
    }

    /// The workflow file of `owner/repo/path@ref`.
    pub(in crate::commands::plan) fn workflow_path(
        given: &WorkflowRef,
        repository: &Repository,
    ) -> Option<WorkflowPath> {
        let text = given.as_ref();
        let (path, _) = text.split_once('@').unwrap_or((text, ""));
        let path = path.strip_prefix(&format!("{repository}/"))?;
        Some(WorkflowPath(path.to_owned()))
    }

    /// The key a run attempt's plan is stored under.
    pub(in crate::commands::plan) fn key(&self, run: RunRef) -> RunKey {
        RunKey {
            repository: self.repository.clone(),
            run: crate::environment::RunId(run.run.0),
            attempt: crate::environment::RunAttempt(run.attempt.0),
        }
    }
}
