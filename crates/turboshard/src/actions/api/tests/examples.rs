//! GitHub's own list examples.

use bolero_generator::TypeGenerator;
use serde_json::Value;

use super::support::{self, parse_example_json};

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
    /// How many items the example holds.
    pub(super) fn item_count(self) -> usize {
        let (text, key) = match self {
            Self::RunnerGroups => (support::RUNNER_GROUPS, "runner_groups"),
            Self::RunnersInGroup => (support::RUNNERS_IN_GROUP, "runners"),
            Self::RunnersForOrg => (support::RUNNERS_FOR_ORG, "runners"),
            Self::RunnersForRepo => (support::RUNNERS_FOR_REPO, "runners"),
            Self::WorkflowRuns => (support::WORKFLOW_RUNS, "workflow_runs"),
        };
        parse_example_json(text)
            .get(key)
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    }
}
