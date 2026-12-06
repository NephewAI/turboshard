//! GitHub's list examples, read through the client.

use crate::tests::support::CaseBudget;
use bolero::check;

use super::examples::ExampleListing;
use super::support::{
    self, ApiCase, Failure, block_on_case, make_list_answer,
    set_head_repository, take_first_example,
};
use super::{BUILD_FILE, BUILD_RUNS};
use camino::Utf8PathBuf;
use crate::actions::api::{RunQuery};

impl ExampleListing {
    /// Serves every example under the case's own paths.
    async fn serve_examples(case: &ApiCase) {
        let runs = set_head_repository(
            take_first_example(support::WORKFLOW_RUNS, "workflow_runs"),
            &case.repo_slug().to_string(),
        );
        case.serve_body(
            &case.org_path("/actions/runner-groups"),
            support::RUNNER_GROUPS,
        )
        .await;
        case.serve_body(
            &case.org_path("/actions/runner-groups/1/runners"),
            support::RUNNERS_IN_GROUP,
        )
        .await;
        case.serve_body(
            &case.repo_path("/actions/runners"),
            support::RUNNERS_FOR_REPO,
        )
        .await;
        case.serve_body(
            &case.repo_path(BUILD_RUNS),
            make_list_answer("workflow_runs", &[runs], 1),
        )
        .await;
    }

    /// Serves the example and reads it through the client.
    async fn read_example(self) -> Result<usize, Failure> {
        let case = ApiCase::open_case()?;
        Self::serve_examples(&case).await;
        let github = case.github_client(support::TOKEN)?;
        let group = "Default".to_owned();
        let query = RunQuery {
            workflow: Utf8PathBuf::from(BUILD_FILE),
            ..RunQuery::default()
        };
        let org = case.repo_slug().owner;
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
