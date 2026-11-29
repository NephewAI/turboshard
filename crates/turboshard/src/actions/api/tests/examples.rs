//! GitHub's own list examples, parsed and read through the client.

use bolero::check;
use bolero_generator::TypeGenerator;
use octocrab::models::actions::SelfHostedRunner;
use octocrab::models::workflows::Run;
use serde_json::Value;

use super::support::{self, Example};
use crate::actions::api::wire::WireGroup;

/// A list operation whose example response GitHub's description carries.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum ExampleListing {
    /// An organization's runner groups.
    RunnerGroups,
    /// The runners of one runner group.
    RunnersInGroup,
    /// An organization's runners.
    RunnersForOrg,
    /// A repository's runners.
    RunnersForRepo,
    /// A repository's workflow runs.
    WorkflowRuns,
}

impl ExampleListing {
    /// The example and the array in it that holds the items.
    fn example_and_array(self) -> (&'static str, &'static str) {
        match self {
            Self::RunnerGroups => (support::RUNNER_GROUPS, "runner_groups"),
            Self::RunnersInGroup => (support::RUNNERS_IN_GROUP, "runners"),
            Self::RunnersForOrg => (support::RUNNERS_FOR_ORG, "runners"),
            Self::RunnersForRepo => (support::RUNNERS_FOR_REPO, "runners"),
            Self::WorkflowRuns => (support::WORKFLOW_RUNS, "workflow_runs"),
        }
    }

    /// How many items the example holds.
    pub(super) fn item_count(self) -> usize {
        let (text, key) = self.example_and_array();
        Example::json(text)
            .get(key)
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    }

    /// How many items octocrab's models read out of the example.
    fn parsed_item_count(self) -> Result<usize, serde_json::Error> {
        let (text, key) = self.example_and_array();
        let items = Example::json(text).get(key).cloned().unwrap_or_default();
        Ok(match self {
            Self::RunnerGroups => Self::count_array_items::<WireGroup>(items)?,
            Self::RunnersInGroup
            | Self::RunnersForOrg
            | Self::RunnersForRepo => {
                Self::count_array_items::<SelfHostedRunner>(items)?
            }
            Self::WorkflowRuns => Self::count_array_items::<Run>(items)?,
        })
    }

    /// How many `T` the JSON array holds.
    fn count_array_items<T: serde::de::DeserializeOwned>(
        items: Value,
    ) -> Result<usize, serde_json::Error> {
        Ok(serde_json::from_value::<Vec<T>>(items)?.len())
    }
}

#[test]
fn each_list_example_deserializes_into_the_generated_types() {
    check!().with_type::<ExampleListing>().for_each(|listing| {
        assert_eq!(
            listing.parsed_item_count().ok(),
            Some(listing.item_count())
        );
        assert!(listing.item_count() > 0);
    });
}
