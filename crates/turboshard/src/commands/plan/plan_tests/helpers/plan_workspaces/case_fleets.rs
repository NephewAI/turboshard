//! Test code for what a case's GitHub mock serves about runners.

use std::time::Duration;

use bolero_generator::TypeGenerator;
use httpmock::Method;
use serde_json::{Map, Value, json};
use turboshard_plan::{RunnerConnection, RunnerJobState};

use super::PlanCase;
use crate::lib_tests::helpers::shared_mocks::MOCK_SERVER;

/// The runners of a repository, as GitHub recorded them.
const RUNNERS: &str =
    include_str!("../../../../../github/fixtures/runners.json");

/// The runner groups of the organization, as GitHub recorded them.
const GROUPS: &str =
    include_str!("../../../../../github/fixtures/runner-groups.json");

/// The token that the run itself carries.
pub(crate) const RUN_TOKEN: &str = "run-token";

/// Whether a runner carries the label that the pools ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum RunnerLabel {
    /// The runner has the label.
    Carries,
    /// The runner has another label.
    Lacks,
}

/// A runner as a fleet lists it.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct ListedRunner {
    /// Whether the runner is connected.
    pub(crate) presence: RunnerConnection,
    /// Whether the runner is running a job.
    pub(crate) activity: RunnerJobState,
    /// The label that the runner carries.
    pub(crate) tag: RunnerLabel,
}

/// What GitHub does when a fleet is asked.
#[derive(Debug, Clone)]
pub(crate) enum FleetServing {
    /// GitHub lists these runners.
    Runners(Vec<ListedRunner>),
    /// GitHub refuses the request.
    Refused,
    /// GitHub answers after this much time.
    After(Duration),
}

/// Where the runners of a fleet are listed.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum FleetPlace {
    /// The runners of the repository itself.
    Repository,
    /// The first runner group of the organization.
    Group,
}

impl PlanCase {
    /// Serves the fleet at `place` to callers that present `token`.
    pub(crate) fn serve_fleet(
        &self,
        place: FleetPlace,
        token: &str,
        served: &FleetServing,
    ) {
        let owner = self.owner_name();
        let path = match place {
            FleetPlace::Repository => {
                format!("/repos/{owner}/repo/actions/runners")
            }
            FleetPlace::Group => {
                self.serve_groups(token);
                format!("/orgs/{owner}/actions/runner-groups/1/runners")
            }
        };
        let bearer = format!("Bearer {token}");
        let served = served.clone();
        MOCK_SERVER.mock(|when, then| {
            when.method(Method::GET)
                .path(path)
                .header("authorization", bearer);
            match served {
                FleetServing::Runners(listed) => {
                    then.status(200).body(Self::runners_json(&listed));
                }
                FleetServing::Refused => {
                    then.status(403);
                }
                FleetServing::After(wait) => {
                    let empty = Self::runners_json(&[]);
                    then.status(200).body(empty).delay(wait);
                }
            }
        });
    }

    /// Serves the runner groups of the organization to callers that present
    /// `token`.
    fn serve_groups(&self, token: &str) {
        let path = format!("/orgs/{}/actions/runner-groups", self.owner_name());
        let bearer = format!("Bearer {token}");
        MOCK_SERVER.mock(|when, then| {
            when.method(Method::GET)
                .path(path)
                .header("authorization", bearer);
            then.status(200).body(GROUPS);
        });
    }

    /// Gives the fixture's first runner once for every listed runner, each
    /// edited to match.
    fn runners_json(listed: &[ListedRunner]) -> String {
        let fixture: Value = serde_json::from_str(RUNNERS).unwrap_or_default();
        let template = fixture.pointer("/runners/0").cloned();
        let runners: Vec<Value> = listed
            .iter()
            .zip(1u32..)
            .map(|(each, id)| Self::runner_json(template.as_ref(), *each, id))
            .collect();
        json!({"total_count": runners.len(), "runners": runners}).to_string()
    }

    /// Edits the template into the listed runner.
    fn runner_json(
        template: Option<&Value>,
        listed: ListedRunner,
        id: u32,
    ) -> Value {
        let mut runner = template
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_else(Map::new);
        let status = match listed.presence {
            RunnerConnection::Online => "online",
            RunnerConnection::Offline => "offline",
        };
        let name = match listed.tag {
            RunnerLabel::Carries => "x",
            RunnerLabel::Lacks => "y",
        };
        let label = json!({"id": 1, "name": name, "type": "custom"});
        runner.insert("id".to_owned(), json!(id));
        runner.insert("status".to_owned(), json!(status));
        runner.insert(
            "busy".to_owned(),
            json!(listed.activity == RunnerJobState::Busy),
        );
        runner.insert("labels".to_owned(), json!([label]));
        Value::Object(runner)
    }
}
