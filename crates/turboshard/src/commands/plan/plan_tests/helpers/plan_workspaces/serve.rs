//! What a case's GitHub and cache mocks serve.

use std::time::Duration;

use httpmock::Method;
use serde_json::{Value, json};

use super::case::{PlanCase, PlanSetup};
use crate::lib_tests::helpers::mock_github::{
    MockGithub, RUNNER_GROUPS, RUNNERS, TOKEN,
};

/// A runner as GitHub lists it.
#[derive(Clone, Copy)]
pub(crate) struct Runner {
    pub(crate) status: &'static str,
    pub(crate) busy: bool,
    pub(crate) label: &'static str,
}

/// An online, idle runner with the label that the pools ask for.
pub(crate) const FREE: Runner = Runner {
    status: "online",
    busy: false,
    label: "x",
};

/// What GitHub answers when a fleet is probed.
pub(crate) enum Reply {
    Runners(&'static [Runner]),
    Refused,
    /// Answers 1.5 s late, after the old probe deadline of 0.8 s.
    Slow(&'static [Runner]),
}

/// The unfinished run of the workflow whose jobs a `Queue` lists.
const OTHER_RUN: u64 = 7001;

/// What GitHub answers about the jobs that other runs have queued.
pub(crate) enum Queue {
    /// Another unfinished run holds one queued job for each label.
    Jobs(&'static [&'static str]),
    Refused,
}

/// Where a fleet's runners are listed.
#[derive(Clone, Copy)]
pub(crate) enum FleetPlace {
    Repository,
    Group,
}

/// The token that a fleet probes with.
pub(crate) enum Token {
    /// The run's token, because the pool names none.
    Run,
    /// The pool's own token, read from its `token-env`, which sees `Reply`.
    Own(Reply),
    /// The run's token, because the `token-env` variable is unset.
    Unset,
}

/// A fixed fleet whose pool probes where `place` says with `token`.
pub(crate) struct Fleet {
    place: FleetPlace,
    token: Token,
    reserve: u16,
}

impl Reply {
    /// Gives the status, body and delay of GitHub's answer.
    fn answer(&self) -> (u16, String, Duration) {
        match self {
            Self::Runners(runners) => {
                (200, runners_json(runners), Duration::ZERO)
            }
            Self::Refused => (
                403,
                json!({"message": "Forbidden"}).to_string(),
                Duration::ZERO,
            ),
            Self::Slow(runners) => {
                (200, runners_json(runners), Duration::from_millis(1500))
            }
        }
    }
}

impl Fleet {
    pub(crate) const fn repository(token: Token, reserve: u16) -> Self {
        Self {
            place: FleetPlace::Repository,
            token,
            reserve,
        }
    }

    pub(crate) const fn group(token: Token, reserve: u16) -> Self {
        Self {
            place: FleetPlace::Group,
            token,
            reserve,
        }
    }
}

impl PlanCase {
    /// Serves the case's recent push runs, newest first.
    pub(crate) fn serve_recent(&self, runs: &[u64]) {
        self.serve_recent_after(runs, Duration::ZERO);
    }

    /// Serves the recent push runs as [`Self::serve_recent`] does, each listing
    /// answered after `delay`.
    pub(crate) fn serve_recent_after(&self, runs: &[u64], delay: Duration) {
        self.serve_listing_after("push", Some("main"), runs, delay);
        self.serve_listing_after("merge_group", None, &[], delay);
    }

    /// Serves the completed runs `runs` that an `event` started, listed for
    /// `branch` when there is one.
    pub(crate) fn serve_listing(
        &self,
        event: &str,
        branch: Option<&str>,
        runs: &[u64],
    ) {
        self.serve_listing_after(event, branch, runs, Duration::ZERO);
    }

    /// Serves the completed runs `runs` listed for `branch` whatever event
    /// started them.
    pub(crate) fn serve_branch_listing(&self, branch: &str, runs: &[u64]) {
        let listed: Vec<Value> =
            runs.iter().map(|id| self.run_json(*id)).collect();
        let body =
            json!({"total_count": listed.len(), "workflow_runs": listed});
        let path = self.workflows_path();
        MockGithub::serve_route(Method::GET, &path, |when, then| {
            when.query_param("branch", branch);
            then.status(200).body(body.to_string());
        });
    }

    /// Serves the listing as [`Self::serve_listing`] does, answered after
    /// `delay`.
    pub(crate) fn serve_listing_after(
        &self,
        event: &str,
        branch: Option<&str>,
        runs: &[u64],
        delay: Duration,
    ) {
        let listed: Vec<Value> =
            runs.iter().map(|id| self.run_json(*id)).collect();
        let body =
            json!({"total_count": listed.len(), "workflow_runs": listed});
        let path = self.workflows_path();
        MockGithub::serve_route(Method::GET, &path, |when, then| {
            let when = when.query_param("event", event);
            if let Some(branch) = branch {
                when.query_param("branch", branch);
            }
            then.status(200).body(body.to_string()).delay(delay);
        });
    }

    /// Serves the pull request numbered `number`, which wants to merge
    /// `branch`.
    pub(crate) fn serve_pull(&self, number: u64, branch: &str) {
        let path = format!("/repos/{}/repo/pulls/{number}", self.owner_name());
        let body = json!({"number": number, "head": {"ref": branch}});
        MockGithub::serve_route(Method::GET, &path, |_, then| {
            then.status(200).body(body.to_string());
        });
    }

    /// Serves one run by its number.
    pub(crate) fn serve_run(&self, id: u64) {
        let path =
            format!("/repos/{}/repo/actions/runs/{id}", self.owner_name());
        MockGithub::serve_route(Method::GET, &path, |_, then| {
            then.status(200).body(self.run_json(id).to_string());
        });
    }

    /// Answers every listing of recent runs with `status` after `delay`.
    pub(crate) fn serve_recent_trouble(&self, delay: Duration, status: u16) {
        let path = self.workflows_path();
        MockGithub::serve_route(Method::GET, &path, |_, then| {
            then.status(status).delay(delay);
        });
    }

    /// Serves the cache's artifact reads after `wait`, keeps every upload and
    /// gives the API URL.
    pub(crate) fn serve_slow_cache(&self, wait: Duration) -> String {
        self.serve_artifacts(Method::GET, 200, wait);
        self.serve_artifacts(Method::PUT, 200, Duration::ZERO);
        self.serve_artifacts(Method::HEAD, 200, Duration::ZERO);
        MockGithub::base_url()
    }

    /// Refuses every upload to the cache, holds no artifact and gives the API
    /// URL.
    pub(crate) fn serve_refusing_cache(&self) -> String {
        self.serve_artifacts(Method::PUT, 400, Duration::ZERO);
        self.serve_artifacts(Method::HEAD, 404, Duration::ZERO);
        MockGithub::base_url()
    }

    /// Answers the team's `method` requests for artifacts with `status` after
    /// `wait`.
    fn serve_artifacts(&self, method: Method, status: u16, wait: Duration) {
        let team = MockGithub(self.id).team_id();
        MockGithub::serve_any(|when, then| {
            when.method(method)
                .path_prefix("/v8/artifacts/")
                .query_param("teamId", team);
            then.status(status).delay(wait);
        });
    }

    /// Writes a config with an unlimited pool and one pool per fleet, serves
    /// what the run's token and each fleet's own token see, and gives the plan.
    pub(crate) fn serve_fleets(
        &self,
        run: &Reply,
        fleets: &[Fleet],
    ) -> PlanSetup {
        self.serve_queued_fleets(run, fleets, &Queue::Jobs(&[]))
    }

    /// Serves the fleets as [`Self::serve_fleets`] does, and the jobs that
    /// other runs have queued as `queue` says.
    pub(crate) fn serve_queued_fleets(
        &self,
        run: &Reply,
        fleets: &[Fleet],
        queue: &Queue,
    ) -> PlanSetup {
        self.serve_queue(queue);
        let pools: String = fleets
            .iter()
            .enumerate()
            .map(|(at, fleet)| fleet.config(at))
            .collect();
        let head = "tasks: [build, test]\npools:\n  box: { runs-on: x }\n";
        self.write(".github/turboshard.yml", &format!("{head}{pools}"));
        for place in [FleetPlace::Repository, FleetPlace::Group] {
            self.serve_fleet(place, TOKEN, run);
        }
        let mut setup = PlanSetup::for_run(5001);
        for (at, fleet) in fleets.iter().enumerate() {
            if let Token::Own(reply) = &fleet.token {
                let token = format!("tok-{at}");
                self.serve_fleet(fleet.place, &token, reply);
                setup =
                    setup.with_variable(&format!("POOL_TOKEN_{at}"), &token);
            }
        }
        setup
    }

    /// Serves the unfinished runs of the workflow and their queued jobs.
    pub(crate) fn serve_queue(&self, queue: &Queue) {
        let runs =
            json!({"workflow_runs": [{"id": OTHER_RUN, "status": "queued"}]});
        let status = if matches!(queue, Queue::Refused) {
            403
        } else {
            200
        };
        MockGithub::serve_route(
            Method::GET,
            &self.workflows_path(),
            |when, then| {
                when.query_param_exists("created");
                then.status(status).body(runs.to_string());
            },
        );
        if let Queue::Jobs(labels) = queue {
            self.serve_queued_jobs(labels);
        }
    }

    /// Serves the queued jobs of the other run, one for each label.
    fn serve_queued_jobs(&self, labels: &[&str]) {
        let jobs: Vec<Value> = (1u32..)
            .zip(labels)
            .map(|(id, label)| {
                json!({"id": id, "status": "queued", "labels": [label]})
            })
            .collect();
        let path = format!(
            "/repos/{}/repo/actions/runs/{OTHER_RUN}/jobs",
            self.owner_name()
        );
        MockGithub::serve_route(Method::GET, &path, |_, then| {
            let body = json!({"total_count": jobs.len(), "jobs": jobs});
            then.status(200).body(body.to_string());
        });
    }

    /// Serves the fleet at `place` to callers that present `token`.
    pub(crate) fn serve_fleet(
        &self,
        place: FleetPlace,
        token: &str,
        reply: &Reply,
    ) {
        let owner = self.owner_name();
        let bearer = format!("Bearer {token}");
        let path = match place {
            FleetPlace::Repository => {
                format!("/repos/{owner}/repo/actions/runners")
            }
            FleetPlace::Group => {
                let groups = format!("/orgs/{owner}/actions/runner-groups");
                MockGithub::serve_route(Method::GET, &groups, |when, then| {
                    when.header("authorization", &bearer);
                    then.status(200).body(RUNNER_GROUPS);
                });
                format!("/orgs/{owner}/actions/runner-groups/1/runners")
            }
        };
        let (status, body, delay) = reply.answer();
        MockGithub::serve_route(Method::GET, &path, |when, then| {
            when.header("authorization", bearer);
            then.status(status).body(body).delay(delay);
        });
    }

    fn workflows_path(&self) -> String {
        format!(
            "/repos/{}/repo/actions/workflows/\
             .github%2Fworkflows%2Fci.yml/runs",
            self.owner_name()
        )
    }

    /// Builds a completed push run of this case's repository.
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

impl Fleet {
    /// Builds the config of the fleet's pool number `index`.
    fn config(&self, index: usize) -> String {
        let probe = match self.place {
            FleetPlace::Repository => "repo-runners: true",
            FleetPlace::Group => "runner-group: Default",
        };
        let token = match self.token {
            Token::Run => String::new(),
            Token::Own(_) | Token::Unset => {
                format!("      token-env: POOL_TOKEN_{index}\n")
            }
        };
        format!(
            "  f{index}:\n    runs-on: label-{index}\n    capacity:\n      \
             {probe}\n      labels: [x]\n      reserve: {}\n{token}",
            self.reserve
        )
    }
}

/// Gives GitHub's example runner once per listed runner, edited to match.
fn runners_json(listed: &[Runner]) -> String {
    let example: Value =
        serde_json::from_str(RUNNERS).expect("example runners");
    let template = example.pointer("/runners/0").expect("a runner");
    let runners: Vec<Value> = listed
        .iter()
        .zip(1u32..)
        .map(|(runner, id)| {
            let mut json = template.clone();
            json["id"] = json!(id);
            json["status"] = json!(runner.status);
            json["busy"] = json!(runner.busy);
            json["labels"] = json!([
                {"id": 1, "name": runner.label, "type": "custom"}
            ]);
            json
        })
        .collect();
    json!({"total_count": runners.len(), "runners": runners}).to_string()
}
