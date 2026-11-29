//! What a case's GitHub mock serves about runners.

use std::time::Duration;

use bolero_generator::TypeGenerator;
use httpmock::Method;
use serde_json::{Map, Value, json};
use turboshard_plan::{RunnerConnection, RunnerJobState};

use super::Case;
use super::mocks::GITHUB;

/// The runners of a repository, as GitHub recorded them.
const RUNNERS: &str =
    include_str!("../../../../actions/api/fixtures/runners-for-repo.json");

/// The org's runner groups, as GitHub recorded them.
const GROUPS: &str =
    include_str!("../../../../actions/api/fixtures/runner-groups.json");

/// The token the run itself carries.
pub(in crate::commands::plan::tests) const RUN_TOKEN: &str = "run-token";

/// Whether a runner carries the label the pools ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(in crate::commands::plan::tests) enum Tag {
    /// It has the label.
    Carries,
    /// It has another.
    Lacks,
}

/// A runner as a fleet lists it.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(in crate::commands::plan::tests) struct Listed {
    /// Whether it is connected.
    pub(in crate::commands::plan::tests) presence: RunnerConnection,
    /// Whether it is running a job.
    pub(in crate::commands::plan::tests) activity: RunnerJobState,
    /// Its label.
    pub(in crate::commands::plan::tests) tag: Tag,
}

/// What GitHub does when a fleet is asked.
#[derive(Debug, Clone)]
pub(in crate::commands::plan::tests) enum Served {
    /// Lists these runners.
    Runners(Vec<Listed>),
    /// Refuses.
    Refused,
    /// Answers after this long.
    After(Duration),
}

/// Where a fleet's runners are listed.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(in crate::commands::plan::tests) enum Where {
    /// The repository's own runners.
    Repository,
    /// The org's first runner group.
    Group,
}

impl Case {
    /// Serves the fleet at `place` to callers with `token`.
    pub(in crate::commands::plan::tests) fn serve_fleet(
        &self,
        place: Where,
        token: &str,
        served: &Served,
    ) {
        let owner = self.owner_name();
        let path = match place {
            Where::Repository => format!("/repos/{owner}/repo/actions/runners"),
            Where::Group => {
                self.serve_groups(token);
                format!("/orgs/{owner}/actions/runner-groups/1/runners")
            }
        };
        let bearer = format!("Bearer {token}");
        let served = served.clone();
        GITHUB.mock(|when, then| {
            when.method(Method::GET)
                .path(path)
                .header("authorization", bearer);
            match served {
                Served::Runners(listed) => {
                    then.status(200).body(Self::runners_json(&listed));
                }
                Served::Refused => {
                    then.status(403);
                }
                Served::After(wait) => {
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
        GITHUB.mock(|when, then| {
            when.method(Method::GET)
                .path(path)
                .header("authorization", bearer);
            then.status(200).body(GROUPS);
        });
    }

    /// The fixture's first runner once per listed runner, as edited.
    fn runners_json(listed: &[Listed]) -> String {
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
    fn runner_json(template: Option<&Value>, listed: Listed, id: u32) -> Value {
        let mut runner = template
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_else(Map::new);
        let status = match listed.presence {
            RunnerConnection::Online => "online",
            RunnerConnection::Offline => "offline",
        };
        let name = match listed.tag {
            Tag::Carries => "x",
            Tag::Lacks => "y",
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
