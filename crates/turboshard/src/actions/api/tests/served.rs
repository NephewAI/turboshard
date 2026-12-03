//! GitHub's list examples, read through the client.

use crate::tests::support::CaseBudget;
use bolero::check;

use super::examples::ExampleListing;
use super::support::{
    self, Case, Failure, block_on_case, make_list_answer, set_head_repository,
    take_first_example,
};
use super::{BUILD_FILE, BUILD_RUNS};
use crate::actions::api::{RunQuery, WorkflowPath};

impl ExampleListing {
    /// Serves every example under the case's own paths.
    async fn serve_examples(case: &Case) {
        let runs = set_head_repository(
            take_first_example(support::WORKFLOW_RUNS, "workflow_runs"),
            &case.slug().to_string(),
        );
        case.serve(&case.org("/actions/runner-groups"), support::RUNNER_GROUPS)
            .await;
        case.serve(
            &case.org("/actions/runner-groups/1/runners"),
            support::RUNNERS_IN_GROUP,
        )
        .await;
        case.serve(&case.repo("/actions/runners"), support::RUNNERS_FOR_REPO)
            .await;
        case.serve(
            &case.repo(BUILD_RUNS),
            make_list_answer("workflow_runs", &[runs], 1),
        )
        .await;
    }

    /// Serves the example and reads it through the client.
    async fn read_example(self) -> Result<usize, Failure> {
        let case = Case::open()?;
        Self::serve_examples(&case).await;
        let github = case.github(support::TOKEN)?;
        let group = "Default".to_owned();
        let query = RunQuery {
            workflow: WorkflowPath(BUILD_FILE.to_owned()),
            ..RunQuery::default()
        };
        let org = case.slug().owner;
        Ok(match self {
            Self::RunnersForRepo | Self::RunnersForOrg => {
                github.repo_runners().await?.len()
            }
            Self::RunnerGroups | Self::RunnersInGroup => {
                github.runner_group_runners(&org, &group).await?.len()
            }
            Self::WorkflowRuns => github.workflow_runs(&query).await?.len(),
        })
    }
}

/// How many cases the property below runs.
static EXAMPLES: CaseBudget = CaseBudget::with_many_cases();

#[tokio::test(flavor = "multi_thread")]
async fn each_example_is_read_through_the_client() {
    check!().with_type::<ExampleListing>().for_each(|listing| {
        if !EXAMPLES.spend_case() {
            return Ok(());
        }
        let found = block_on_case(listing.read_example())?;
        assert!(found > 0 && found <= listing.item_count());
        Ok::<_, Failure>(())
    });
}
