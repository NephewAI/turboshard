//! What a case's GitHub mock serves.

use std::time::Duration;

use httpmock::Method;
use serde_json::{Value, json};

use super::Case;
use super::mocks::GITHUB;

impl Case {
    /// Serves the case's recent runs: push runs on `main`.
    pub(in crate::commands::plan::tests) fn serve_recent(&self, runs: &[u64]) {
        let owner = self.owner_name();
        let listing = |event: &'static str, listed: Vec<Value>| {
            let body =
                json!({"total_count": listed.len(), "workflow_runs": listed});
            let path = format!(
                "/repos/{owner}/repo/actions/workflows/\
                 .github%2Fworkflows%2Fci.yml/runs"
            );
            GITHUB.mock(|when, then| {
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
    pub(in crate::commands::plan::tests) fn serve_run(&self, id: u64) {
        let body = self.run_json(id).to_string();
        let path =
            format!("/repos/{}/repo/actions/runs/{id}", self.owner_name());
        GITHUB.mock(|when, then| {
            when.method(Method::GET).path(path);
            then.status(200).body(body);
        });
    }

    /// A completed run of this case's repository, as GitHub lists it.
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

impl Case {
    /// Answers every listing of the case's recent runs with `trouble`.
    pub(in crate::commands::plan::tests) fn serve_recent_trouble(
        &self,
        trouble: Duration,
        status: u16,
    ) {
        let path = format!(
            "/repos/{}/repo/actions/workflows/\
             .github%2Fworkflows%2Fci.yml/runs",
            self.owner_name()
        );
        GITHUB.mock(|when, then| {
            when.method(Method::GET).path(path);
            then.status(status).delay(trouble);
        });
    }
}

impl Case {
    /// Serves the case's artifact reads after `wait`, and gives the API's URL.
    pub(in crate::commands::plan::tests) fn serve_slow_cache(
        &self,
        wait: Duration,
    ) -> String {
        let team = format!("team_plan_{}", self.id);
        GITHUB.mock(|when, then| {
            when.method(Method::GET)
                .path_prefix("/v8/artifacts/")
                .query_param("teamId", team);
            then.status(200).delay(wait);
        });
        GITHUB.base_url()
    }
}
