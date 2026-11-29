//! Why the run could not be built or read.

use turboshard_plan::{CommaList, TaskCount, TaskKey, TaskListError};

use super::Said;
use crate::exit::{Classified, Exit};

/// Why the run could not be built or read.
#[derive(Debug, thiserror::Error)]
pub enum GraphError {
    /// Turbo's configuration did not resolve.
    #[error("turbo config: {0}")]
    Config(Box<turborepo_config::Error>),
    /// The run options did not resolve.
    #[error("turbo options: {0}")]
    Opts(Box<turborepo_run_opts::Error>),
    /// The run builder failed.
    #[error("turbo run: {0}")]
    Run(Box<turborepo_run::Error>),
    /// Turbo's query layer failed.
    #[error("turbo query: {0}")]
    Query(Box<turborepo_query_api::Error>),
    /// A task of the run has no definition.
    #[error("turbo has no definition for {0}")]
    MissingDefinition(TaskKey),
    /// The tasks do not form a list of positions.
    #[error("the run's tasks: {0}")]
    Tasks(#[from] TaskListError),
    /// The blocking thread died.
    #[error("the graph thread failed: {0}")]
    Join(Said),
    /// The stock and shared walks hash differently.
    #[error(
        "the stock and shared walks disagree on {total} task(s), first {first}"
    )]
    WalksDisagree {
        /// The first tasks that differ.
        first: CommaList<TaskKey>,
        /// How many differ.
        total: TaskCount,
    },
}

/// Wraps turbo's error types in boxes.
macro_rules! from_turbo {
    ($($error:ty => $variant:ident),*) => {$(
        impl From<$error> for GraphError {
            fn from(error: $error) -> Self {
                Self::$variant(Box::new(error))
            }
        }
    )*};
}

from_turbo!(
    turborepo_config::Error => Config,
    turborepo_run_opts::Error => Opts,
    turborepo_run::Error => Run,
    turborepo_query_api::Error => Query
);

impl Classified for GraphError {
    fn exit(&self) -> Exit {
        match self {
            Self::Run(run)
                if matches!(
                    **run,
                    turborepo_run::Error::Builder(
                        turborepo_engine::BuilderError::MissingTasks(_)
                    )
                ) =>
            {
                Exit::Config
            }
            _ => Exit::Turbo,
        }
    }
}
