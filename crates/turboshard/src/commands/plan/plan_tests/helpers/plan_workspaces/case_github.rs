//! Test code for what a case's GitHub mock serves.

use std::time::Duration;

use httpmock::Method;
use serde_json::{Value, json};

use super::PlanCase;
use crate::lib_tests::helpers::shared_mocks::MOCK_SERVER;

impl PlanCase {
    /// Serves the case's recent runs, which are push runs on `main`.
    pub(crate) fn serve_recent(&self, runs: &[u64]) {
        let owner = self.owner_name();
        let listing = |event: &'static str, listed: Vec<Value>| {
            let body =
                json!({"total_count": listed.len(), "workflow_runs": listed});
            let path = format!(
                "/repos/{owner}/repo/actions/workflows/\
                 .github%2Fworkflows%2Fci.yml/runs"
            );
            MOCK_SERVER.mock(|when, then| {
                when.method(Method::GET)
                    .path(path)
                    .query_param("event", event);
                then.status(200).body(body.to_string());
            });
        };
        let pushes = runs.iter().map(|id| self.run_json(*id)).collect();
        listing("push", pushes);
        listing("merge_group", Vec::new());
    }

    /// Serves one run by its number.
    pub(crate) fn serve_run(&self, id: u64) {
        let body = self.run_json(id).to_string();
        let path =
            format!("/repos/{}/repo/actions/runs/{id}", self.owner_name());
        MOCK_SERVER.mock(|when, then| {
            when.method(Method::GET).path(path);
            then.status(200).body(body);
        });
    }

    /// Builds a completed run of this case's repository, as GitHub lists it.
    fn run_json(&self, id: u64) -> Value {
        json!({
            "id": id,
            "run_attempt": 1,
            "status": "completed",
            "event": "push",
            "head_branch": "main",
            "head_repository": {
                "full_name": format!("{}/repo", self.owner_name())
            },
            "updated_at": "2026-01-01T00:00:00Z",
        })
    }
}

impl PlanCase {
    /// Answers every listing of the case's recent runs with the failure
    /// `trouble`.
    pub(crate) fn serve_recent_trouble(&self, trouble: Duration, status: u16) {
        let path = format!(
            "/repos/{}/repo/actions/workflows/\
             .github%2Fworkflows%2Fci.yml/runs",
            self.owner_name()
        );
        MOCK_SERVER.mock(|when, then| {
            when.method(Method::GET).path(path);
            then.status(status).delay(trouble);
        });
    }
}

impl PlanCase {
    /// Serves the case's artifact reads after `wait` and gives the URL of the
    /// API.
    pub(crate) fn serve_slow_cache(&self, wait: Duration) -> String {
        let team = self.mock_case().team_id();
        MOCK_SERVER.mock(|when, then| {
            when.method(Method::GET)
                .path_prefix("/v8/artifacts/")
                .query_param("teamId", team);
            then.status(200).delay(wait);
        });
        MOCK_SERVER.base_url()
    }
}
