//! Loads that fail, and the error they fail with.

use crate::tests::support::Cases;
use bolero::check;
use bolero_generator::TypeGenerator;

use crate::environment::GitRef;
use crate::exit::{Classified, Exit};
use crate::turbo::graph::{Graph, GraphError, RequestedTask, Walk};
use crate::turbo::tests::support::{Block, Budget, Failure, FixtureWorkspace};

/// How many workspaces the property writes.
static CASES: Budget = Budget::of(Cases::MANY);

/// What breaks the load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Fault {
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
struct Broken(FixtureWorkspace, Fault);

impl Fault {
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
    const fn causes(self, error: &GraphError) -> bool {
        matches!(
            (self, error),
            (Self::BadConfig, GraphError::Config(_))
                | (Self::BadConcurrency, GraphError::Opts(_))
                | (Self::BadGlob, GraphError::Query(_))
                | (Self::UnknownTask | Self::BadBase, GraphError::Run(_))
        )
    }
}

impl Fault {
    /// The exit code of the error this fault causes.
    const fn exit(self) -> Exit {
        match self {
            Self::UnknownTask => Exit::Config,
            _ => Exit::Turbo,
        }
    }
}

impl Broken {
    /// Loads the broken workspace and names the error.
    async fn error(&self) -> Result<Option<GraphError>, Failure> {
        let Self(fixture, fault) = self;
        let written = fixture.write()?;
        let mut options = written.options(Walk::Shared);
        if let Some(turbo) = fault.turbo_json() {
            tokio::fs::write(written.root().join("turbo.json"), turbo).await?;
        }
        match fault {
            Fault::UnknownTask => {
                options.tasks.push(RequestedTask::from("nosuch"));
            }
            Fault::BadBase => {
                options.affected_base = Some(GitRef::from("no-such-ref"));
            }
            _ => {}
        }
        let loaded = Graph::load(written.turbo_root()?, options).await;
        Ok(loaded.err())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_broken_load_fails_with_the_error_of_what_broke() {
    check!().with_type::<Broken>().for_each(|broken| {
        if CASES.spend() {
            let error = Block::on(broken.error());
            let causes = error.as_ref().is_ok_and(|error| {
                error.as_ref().is_some_and(|error| broken.1.causes(error))
            });
            assert!(causes, "{:?} {error:?}", broken.1);
            let turbo = error.ok().flatten().map(|error| error.exit());
            assert_eq!(turbo, Some(broken.1.exit()));
        }
    });
}
