//! A listing that mixes this repository's runs with others.

use crate::tests::support::CaseBudget;
use bolero::check;
use bolero_generator::TypeGenerator;
use serde_json::Value;

use super::support::{
    self, ApiCase, Failure, block_on_case, make_list_answer, make_run_example,
    set_example_fields, set_head_repository,
};
use super::{BUILD_FILE, BUILD_RUNS};
use camino::Utf8PathBuf;
use crate::actions::api::{RunQuery};

/// Where a listed run's code came from.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum RunOrigin {
    /// This repository.
    Own,
    /// This repository, as GitHub's mixed-case name for it.
    OwnShouting,
    /// A pull request from a fork's `main`, as GitHub's example would list it.
    Fork,
    /// A pull request from a fork that has been deleted since.
    Deleted,
}

impl RunOrigin {
    /// The run numbered `id` as GitHub lists it in a case's repository.
    fn run_json(self, id: usize, case: &ApiCase) -> Value {
        let id = u64::try_from(id).unwrap_or(0);
        let own = case.repo_slug().to_string();
        let run = make_run_example(id, &own);
        match self {
            Self::Own => run,
            Self::OwnShouting => set_head_repository(run, &own.to_uppercase()),
            Self::Fork => make_run_example(id, "stranger/octo-repo"),
            Self::Deleted => {
                set_example_fields(run, [("head_repository", Value::Null)])
            }
        }
    }

    /// Whether the run belongs in a listing of this repository's own runs.
    fn is_own(self) -> bool {
        matches!(self, Self::Own | Self::OwnShouting)
    }
}

/// A listing that mixes this repository's runs with other repositories'.
#[derive(Debug, TypeGenerator)]
struct MixedRuns {
    /// Where each listed run came from.
    origins: [RunOrigin; 8],
}

impl MixedRuns {
    /// Lists the runs and checks only this repository's come back.
    async fn check_repo_runs(&self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        let runs: Vec<_> = (1..)
            .zip(self.origins)
            .map(|(id, origin)| origin.run_json(id, &case))
            .collect();
        let body = make_list_answer("workflow_runs", &runs, runs.len());
        case.serve_body(&case.repo_path(BUILD_RUNS), body).await;
        let query = RunQuery {
            workflow: Utf8PathBuf::from(BUILD_FILE),
            ..RunQuery::default()
        };
        let found = case
            .github_client(support::TOKEN)?
            .workflow_runs(&query)
            .await?;
        let found: Vec<_> = found.into_iter().map(|run| run.id.0).collect();
        let own: Vec<_> = (1..)
            .zip(self.origins)
            .filter(|(_, origin)| origin.is_own())
            .map(|(id, _)| id)
            .collect();
        assert_eq!(found, own);
        Ok(())
    }
}

/// How many cases the property below runs.
static MIXED: CaseBudget = CaseBudget::with_many_cases();

#[tokio::test(flavor = "multi_thread")]
async fn only_runs_of_this_repositorys_own_code_are_listed() {
    check!().with_type::<MixedRuns>().for_each(|mixed| {
        if !MIXED.spend_case() {
            return Ok(());
        }
        block_on_case(mixed.check_repo_runs())
    });
}
