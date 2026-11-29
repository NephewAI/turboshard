//! GitHub's list examples, read through the client.

use crate::tests::support::{Budget, Cases};
use bolero::check;

use super::examples::Listing;
use super::support::{self, Block, Case, Example, Failure};
use super::{BUILD_FILE, BUILD_RUNS};
use crate::actions::api::{RunQuery, RunnerGroupName, WorkflowPath};

impl Listing {
    /// Serves every example under the case's own paths.
    async fn serve(case: &Case) {
        let runs = Example::headed_by(
            Example::first(support::WORKFLOW_RUNS, "workflow_runs"),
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
            Example::list("workflow_runs", &[runs], 1),
        )
        .await;
    }

    /// Serves the example and reads it through the client.
    async fn read(self) -> Result<usize, Failure> {
        let case = Case::open()?;
        Self::serve(&case).await;
        let github = case.github(support::TOKEN)?;
        let group = RunnerGroupName("Default".to_owned());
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
static EXAMPLES: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn each_example_is_read_through_the_client() {
    check!().with_type::<Listing>().for_each(|listing| {
        if !EXAMPLES.spend() {
            return Ok(());
        }
        let found = Block::on(listing.read())?;
        assert!(found > 0 && found <= listing.items());
        Ok::<_, Failure>(())
    });
}
