//! Test code that serves GitHub's answer to a list of runs from the mock.

use httpmock::{Method, Mock};
use serde_json::{Value, json};

use super::StepFixture;
use crate::commands::commands_tests::command_cases::mock::MockCase;

/// A listing of the runs of a case's repository.
pub(crate) struct RunListing<'a>(pub(crate) &'a StepFixture);

impl RunListing<'_> {
    /// Gives the JSON of the listing with the given run ids.
    fn build_listing_json(&self, ids: &[u16]) -> Value {
        let repository = self.0.case.repository_name();
        let run = |id: &u16| {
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
        json!({ "total_count": ids.len(), "workflow_runs": runs })
    }

    /// Answers the listing for the branch `feat` and the event `pull_request`
    /// only.
    pub(crate) fn serve_listing(&self, ids: &[u16]) -> Mock<'static> {
        let repository = self.0.case.repository_name();
        let path = format!("/repos/{repository}/actions/workflows/ci.yml/runs");
        let body = self.build_listing_json(ids);
        MockCase::github_mock().mock(|when, then| {
            when.method(Method::GET)
                .path(path)
                .query_param("branch", "feat")
                .query_param("event", "pull_request");
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    /// Builds the variables of a pull request's gate step, signed in to the
    /// mock.
    pub(crate) fn pull_request_variables(&self) -> Vec<(&'static str, String)> {
        let repository = self.0.case.repository_name();
        let workflow =
            format!("{repository}/.github/workflows/ci.yml@refs/pull/7/merge");
        vec![
            ("GITHUB_API_URL", MockCase::github_mock().base_url()),
            ("INPUT_GITHUB-TOKEN", "token".to_owned()),
            ("GITHUB_WORKFLOW_REF", workflow),
            ("GITHUB_EVENT_NAME", "pull_request".to_owned()),
            ("GITHUB_HEAD_REF", "feat".to_owned()),
            ("GITHUB_REF_NAME", "7/merge".to_owned()),
        ]
    }
}
