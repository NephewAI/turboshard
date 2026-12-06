//! What a case's GitHub mock serves about runners.

use std::time::Duration;

use bolero_generator::TypeGenerator;
use httpmock::Method;
use serde_json::{Map, Value, json};
use turboshard_plan::{RunnerConnection, RunnerJobState};

use super::PlanCase;
use crate::tests::support::MOCK_SERVER;

/// The runners of a repository, as GitHub recorded them.
const RUNNERS: &str =
    include_str!("../../../../actions/api/fixtures/runners-for-repo.json");

/// The org's runner groups, as GitHub recorded them.
const GROUPS: &str =
    include_str!("../../../../actions/api/fixtures/runner-groups.json");

/// The token the run itself carries.
pub(crate) const RUN_TOKEN: &str = "run-token";

/// Whether a runner carries the label the pools ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum RunnerLabel {
    /// It has the label.
    Carries,
    /// It has another.
    Lacks,
}

/// A runner as a fleet lists it.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct ListedRunner {
    /// Whether it is connected.
    pub(crate) presence: RunnerConnection,
    /// Whether it is running a job.
    pub(crate) activity: RunnerJobState,
    /// Its label.
    pub(crate) tag: RunnerLabel,
}

/// What GitHub does when a fleet is asked.
#[derive(Debug, Clone)]
pub(crate) enum FleetServing {
    /// Lists these runners.
    Runners(Vec<ListedRunner>),
    /// Refuses.
    Refused,
    /// Answers after this long.
    After(Duration),
}

/// Where a fleet's runners are listed.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum FleetPlace {
    /// The repository's own runners.
    Repository,
    /// The org's first runner group.
    Group,
}

impl PlanCase {
    /// Serves the fleet at `place` to callers with `token`.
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

    /// Serves the org's groups to callers with `token`.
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

    /// The fixture's first runner once per listed runner, as edited.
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

    /// The template, edited into the listed runner.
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
