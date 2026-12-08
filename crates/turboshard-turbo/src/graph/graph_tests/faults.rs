//! Graph loads that fail, and the error that each failure produces.

use bolero::check;
use bolero_generator::TypeGenerator;

use crate::TurboError;
use crate::graph::{GraphWalk, TaskGraph};
use crate::lib_tests::helpers::workspace_runs::{
    FixtureWorkspace, TestFailure, block_on_case,
};

/// What breaks the load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum GraphFault {
    /// The `turbo.json` file has a `command` of the wrong type.
    BadConfig,
    /// The config lists a task that `turbo.json` lacks.
    UnknownTask,
    /// The affected base is not a git ref.
    BadBase,
    /// The concurrency setting is not a number.
    BadConcurrency,
    /// An input glob does not parse.
    BadGlob,
}

/// A workspace together with the fault that breaks its load.
#[derive(Debug, Clone, TypeGenerator)]
struct BrokenWorkspace(FixtureWorkspace, GraphFault);

impl GraphFault {
    /// Returns the `turbo.json` text that this fault writes, if it writes one.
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

    /// Reports whether `error` is the one that this fault causes.
    const fn is_reported_as(self, error: &TurboError) -> bool {
        matches!(
            (self, error),
            (Self::BadConfig, TurboError::TurboConfig(_))
                | (Self::BadConcurrency, TurboError::TurboOptions(_))
                | (Self::BadGlob, TurboError::TurboQuery(_))
                | (Self::UnknownTask | Self::BadBase, TurboError::TurboRun(_))
        )
    }
}

impl BrokenWorkspace {
    /// Loads the broken workspace and returns the error, or `None` when the
    /// load succeeds.
    async fn load_graph_error(
        &self,
    ) -> Result<Option<TurboError>, TestFailure> {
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
    check!()
        .with_type::<BrokenWorkspace>()
        .with_iterations(24)
        .for_each(|broken| {
            let error = block_on_case(broken.load_graph_error());
            let causes = error.as_ref().is_ok_and(|error| {
                error
                    .as_ref()
                    .is_some_and(|error| broken.1.is_reported_as(error))
            });
            assert!(causes, "{:?} {error:?}", broken.1);
        });
}
