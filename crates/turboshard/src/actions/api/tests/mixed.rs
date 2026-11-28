//! A listing that mixes this repository's runs with others.

use crate::tests::support::{Budget, Cases};
use bolero::check;
use bolero_generator::TypeGenerator;
use serde_json::Value;

use super::BUILD_RUNS;
use super::support::{self, Block, Case, Example, Failure};
use crate::actions::api::{RunQuery, WorkflowPath};

/// Where a listed run's code came from.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Origin {
    /// This repository.
    Own,
    /// This repository, as GitHub's mixed-case name for it.
    OwnShouting,
    /// A pull request from a fork's `main`, as GitHub's example would list it.
    Fork,
    /// A pull request from a fork that has been deleted since.
    Deleted,
}

impl Origin {
    /// The run numbered `id` as GitHub lists it in a case's repository.
    fn json(self, id: usize, case: &Case) -> Value {
        let id = u64::try_from(id).unwrap_or(0);
        let own = case.slug().to_string();
        let run = Example::run(id, &own);
        match self {
            Self::Own => run,
            Self::OwnShouting => Example::headed_by(run, &own.to_uppercase()),
            Self::Fork => Example::with(
                Example::json(support::FORK_RUN),
                [("id", Value::from(id))],
            ),
            Self::Deleted => {
                Example::with(run, [("head_repository", Value::Null)])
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
struct Mixed {
    /// Where each listed run came from.
    origins: [Origin; 8],
}

impl Mixed {
    /// Lists the runs and checks only this repository's come back.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open()?;
        let runs: Vec<_> = (1..)
            .zip(self.origins)
            .map(|(id, origin)| origin.json(id, &case))
            .collect();
        let body = Example::list("workflow_runs", &runs, runs.len());
        case.serve(&case.repo(BUILD_RUNS), body).await;
        let query = RunQuery::new(WorkflowPath(
            ".github/workflows/build.yml".to_owned(),
        ));
        let found = case.github(support::TOKEN)?.workflow_runs(&query).await?;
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
static MIXED: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn only_runs_of_this_repositorys_own_code_are_listed() {
    check!().with_type::<Mixed>().for_each(|mixed| {
        if !MIXED.spend() {
            return Ok(());
        }
        Block::on(mixed.check())
    });
}
