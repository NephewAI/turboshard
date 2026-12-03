//! Loads that fail, and the error they fail with.

use crate::tests::support::CaseCount;
use bolero::check;
use bolero_generator::TypeGenerator;

use crate::graph::{GraphError, GraphWalk, TaskGraph};
use crate::tests::support::{
    CaseBudget, FixtureWorkspace, TestFailure, block_on_case,
};

/// How many workspaces the property writes.
static CASES: CaseBudget = CaseBudget::with_cases(CaseCount::MANY);

/// What breaks the load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum GraphFault {
    /// turbo.json has a `command` of the wrong type.
    BadConfig,
    /// The config lists a task turbo.json lacks.
    UnknownTask,
    /// The affected base is not a ref.
    BadBase,
    /// The concurrency is not a number.
    BadConcurrency,
    /// An input glob does not parse.
    BadGlob,
}

/// A workspace and what breaks its load.
#[derive(Debug, Clone, TypeGenerator)]
struct BrokenWorkspace(FixtureWorkspace, GraphFault);

impl GraphFault {
    /// The turbo.json this fault writes, if it writes one.
    const fn turbo_json(self) -> Option<&'static str> {
        match self {
            Self::BadConfig => Some(r#"{"tasks":{"build":{"command":true}}}"#),
            Self::BadConcurrency => {
                Some(r#"{"concurrency":"abc","tasks":{"build":{},"test":{}}}"#)
            }
            Self::BadGlob => {
                Some(r#"{"tasks":{"build":{"inputs":["["]},"test":{}}}"#)
            }
            Self::UnknownTask | Self::BadBase => None,
        }
    }

    /// Whether `error` is the one this fault causes.
    const fn is_reported_as(self, error: &GraphError) -> bool {
        matches!(
            (self, error),
            (Self::BadConfig, GraphError::Config(_))
                | (Self::BadConcurrency, GraphError::Opts(_))
                | (Self::BadGlob, GraphError::Query(_))
                | (Self::UnknownTask | Self::BadBase, GraphError::Run(_))
        )
    }
}

impl BrokenWorkspace {
    /// Loads the broken workspace and names the error.
    async fn load_graph_error(
        &self,
    ) -> Result<Option<GraphError>, TestFailure> {
        let Self(fixture, fault) = self;
        let written = fixture.write_workspace()?;
        let mut options = written.load_options(GraphWalk::Shared);
        if let Some(turbo) = fault.turbo_json() {
            tokio::fs::write(written.root_dir().join("turbo.json"), turbo)
                .await?;
        }
        match fault {
            GraphFault::UnknownTask => {
                options.tasks.push(String::from("nosuch"));
            }
            GraphFault::BadBase => {
                options.affected_base = Some(String::from("no-such-ref"));
            }
            _ => {}
        }
        let loaded =
            TaskGraph::load_graph(written.turbo_root()?, options).await;
        Ok(loaded.err())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_broken_load_fails_with_the_error_of_what_broke() {
    check!().with_type::<BrokenWorkspace>().for_each(|broken| {
        if CASES.spend_case() {
            let error = block_on_case(broken.load_graph_error());
            let causes = error.as_ref().is_ok_and(|error| {
                error
                    .as_ref()
                    .is_some_and(|error| broken.1.is_reported_as(error))
            });
            assert!(causes, "{:?} {error:?}", broken.1);
        }
    });
}
