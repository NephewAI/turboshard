//! The GitHub client together with the repository and workflow facts the plan
//! needs.

use super::event_file::{EventFile, OwnRuns};
use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;
use crate::github::recent::{BranchEvent, BranchRuns, RecentScope, RunRef};
use camino::Utf8PathBuf;
use eyre::eyre;
use futures::future::OptionFuture;
use turboshard_plan::{PlanStep, RunAttempt, RunId};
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
    /// The runs that come first in the recent-plan lookup, or `None` for events
    /// without any and for pushes and manual runs on the default branch.
    pub(in crate::commands::plan) own_runs: Option<OwnRuns>,
    /// The base branch of a pull request, from `GITHUB_BASE_REF`, whose runs
    /// come after this branch's, or `None` for other events and when it is the
    /// default branch.
    pub(in crate::commands::plan) base_branch: Option<String>,
    /// The running run, which a recent-plan lookup never offers.
    pub(in crate::commands::plan) current_run: RunId,
    /// The attempt of the running run, counted from 1.
    pub(in crate::commands::plan) current_attempt: RunAttempt,
    /// The repository as `owner/name`, used in plan cache keys.
    pub(in crate::commands::plan) repository: String,
    /// The step that is planning, whose plan in another run stands for that
    /// run's plan.
    pub(in crate::commands::plan) step: PlanStep,
}

impl WorkflowHub {
    /// Builds the hub from the run variables and the event file, failing when
    /// the workflow is not in this repository.
    pub(in crate::commands::plan) fn connect_to_github(
        environment: &ProcessEnvironment,
        event: &EventFile,
    ) -> eyre::Result<Self> {
        let run = &environment.guaranteed;
        let client = GitHubClient::try_from(environment)?;
        let repository = run.repository.clone();
        let workflow = Self::workflow_path(&run.workflow_ref, &repository)
            .ok_or_else(|| {
                eyre!("GITHUB_WORKFLOW_REF is no workflow of this repo")
            })?;
        let default_branch = event.default_branch();
        let own_runs = event.own_runs(&run.event_name, &run.ref_name);
        let pulled = BranchEvent::from_event_name(&run.event_name)
            == Some(BranchEvent::PullRequest);
        let base_branch = environment.run.base_ref.clone().filter(|base| {
            pulled && !base.is_empty() && *base != default_branch
        });
        Ok(Self {
            client,
            workflow,
            default_branch,
            own_runs,
            base_branch,
            current_run: run.run_id,
            current_attempt: run.run_attempt,
            repository,
            step: run.step.clone(),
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

    /// Gathers what the recent-plan lookup asks GitHub about, which takes a
    /// call for the branch of a queued pull request.
    pub(in crate::commands::plan) async fn read_recent_scope(
        &self,
    ) -> RecentScope {
        let own = self.own_runs.as_ref().map(|own| self.read_own_branch(own));
        RecentScope {
            workflow: self.workflow.clone(),
            default_branch: self.default_branch.clone(),
            own: OptionFuture::from(own).await.flatten(),
            base: self.base_branch.clone(),
            current: self.current_run,
        }
    }

    /// Reads which branch `own` lies on, or logs a warning and returns `None`
    /// when GitHub does not tell the branch of a queued pull request.
    async fn read_own_branch(&self, own: &OwnRuns) -> Option<BranchRuns> {
        match own {
            OwnRuns::Branch(runs) => Some(runs.clone()),
            OwnRuns::Queued(pull) => {
                let branch = self.client.read_head_branch(*pull).await;
                branch
                    .inspect_err(|error| {
                        tracing::warn!(%error, "couldn't read the queued pull");
                    })
                    .ok()
                    .map(|branch| BranchRuns {
                        event: BranchEvent::PullRequest,
                        branch,
                    })
            }
        }
    }

    /// Builds the cache key under which the plan of the given run attempt is
    /// stored.
    pub(in crate::commands::plan) fn plan_key(&self, run: RunRef) -> RunKey {
        RunKey {
            repository: self.repository.clone(),
            run: run.run,
            attempt: run.attempt,
            step: self.step.clone(),
        }
    }
}
