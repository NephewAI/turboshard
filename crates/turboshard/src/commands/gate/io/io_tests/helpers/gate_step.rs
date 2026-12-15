//! A gate step against the mock GitHub.

use std::sync::atomic::{AtomicU64, Ordering};

use httpmock::{Method, Mock};
use serde_json::{Value, json};
use tempfile::TempDir;
use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::RunKey;

use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::mock_github::MockGithub;
use crate::lib_tests::helpers::{
    build_hosted_plan_step, hosted_step_variables,
};

/// The number of runs that this process stored.
static RUNS: AtomicU64 = AtomicU64::new(1);

/// A gate step of a run of its own, in a repository of its own.
pub(crate) struct GateStep {
    /// A directory for the runner's files.
    dir: TempDir,
    /// The run that the step belongs to.
    key: RunKey,
    /// The case that the step belongs to.
    case: MockGithub,
}

impl GateStep {
    /// Opens a step of a new run.
    pub(crate) fn open() -> Self {
        let case = MockGithub::open_case();
        let key = RunKey {
            repository: case.repository_name().as_str().into(),
            run: RunId(RUNS.fetch_add(1, Ordering::Relaxed)),
            attempt: RunAttempt(1),
            step: build_hosted_plan_step(),
        };
        Self {
            dir: tempfile::tempdir().expect("a temporary directory"),
            key,
            case,
        }
    }

    /// Builds the environment of the step, where `more` replaces any variable.
    pub(crate) fn environment(
        &self,
        more: &[(&str, String)],
    ) -> ProcessEnvironment {
        let dir = self.dir.path().display().to_string();
        let path = |name: &str| format!("{dir}/{name}");
        let own = [
            ("GITHUB_REPOSITORY", self.case.repository_name()),
            ("GITHUB_RUN_ID", self.key.run.0.to_string()),
            ("GITHUB_RUN_ATTEMPT", "1".to_owned()),
            ("GITHUB_WORKSPACE", dir.clone()),
            ("RUNNER_TEMP", dir.clone()),
            ("GITHUB_OUTPUT", path("output")),
            ("GITHUB_STEP_SUMMARY", path("summary")),
            ("GITHUB_PATH", path("path")),
        ];
        let pairs = own.iter().chain(more).map(|(name, value)| {
            (String::from(*name), String::from(value.as_str()))
        });
        let pairs = self.case.turbo_team_values().into_iter().chain(pairs);
        ProcessEnvironment::from_pairs(hosted_step_variables(pairs))
            .expect("the step variables are complete")
    }

    /// Answers the listing of this repository's runs with the given run ids,
    /// for the branch `feat` and the event `pull_request` only.
    pub(crate) fn serve_listing(&self, ids: &[u64]) -> Mock<'static> {
        let repository = self.case.repository_name();
        let path = format!("/repos/{repository}/actions/workflows/ci.yml/runs");
        let run = |id: &u64| {
            json!({
                "id": id,
                "run_attempt": 1,
                "status": "completed",
                "event": "pull_request",
                "head_branch": "feat",
                "head_repository": { "full_name": repository },
                "updated_at": "2024-01-01T00:00:00Z",
            })
        };
        let runs: Vec<Value> = ids.iter().map(run).collect();
        let body = json!({ "total_count": ids.len(), "workflow_runs": runs });
        MockGithub::serve_route(Method::GET, &path, |when, then| {
            when.query_param("branch", "feat")
                .query_param("event", "pull_request");
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    /// Gives the variables of a pull request's gate step signed in to the
    /// mock, where this run has the id `this`.
    pub(crate) fn pull_request_variables(
        &self,
        this: u64,
    ) -> Vec<(&'static str, String)> {
        let repository = self.case.repository_name();
        let workflow =
            format!("{repository}/.github/workflows/ci.yml@refs/pull/7/merge");
        vec![
            ("GITHUB_API_URL", MockGithub::base_url()),
            ("INPUT_GITHUB-TOKEN", "token".to_owned()),
            ("GITHUB_WORKFLOW_REF", workflow),
            ("GITHUB_EVENT_NAME", "pull_request".to_owned()),
            ("GITHUB_HEAD_REF", "feat".to_owned()),
            ("GITHUB_REF_NAME", "7/merge".to_owned()),
            ("GITHUB_RUN_ID", this.to_string()),
        ]
    }
}
