//! One mock GitHub and one client for the whole test process.

use std::future::Future;

use crate::actions::api::{GitHubError, SlugError};

mod case;
mod client;
mod example;
mod raw;
mod seen;
mod serving;
mod session;

pub(in crate::actions::api) use case::Case;
pub(in crate::actions::api) use example::Example;
pub(in crate::actions::api) use raw::Raw;

/// GitHub's example for listing an organization's runner groups.
pub(in crate::actions::api) const RUNNER_GROUPS: &str =
    include_str!("../fixtures/runner-groups.json");

/// GitHub's example for listing the runners of a runner group.
pub(in crate::actions::api) const RUNNERS_IN_GROUP: &str =
    include_str!("../fixtures/runners-in-group.json");

/// GitHub's example for listing an organization's runners.
pub(in crate::actions::api) const RUNNERS_FOR_ORG: &str =
    include_str!("../fixtures/runners-for-org.json");

/// GitHub's example for listing a repository's runners.
pub(in crate::actions::api) const RUNNERS_FOR_REPO: &str =
    include_str!("../fixtures/runners-for-repo.json");

/// GitHub's example for listing a repository's workflow runs.
pub(in crate::actions::api) const WORKFLOW_RUNS: &str =
    include_str!("../fixtures/workflow-runs.json");

/// GitHub's example for getting one workflow run.
pub(in crate::actions::api) const WORKFLOW_RUN: &str =
    include_str!("../fixtures/workflow-run.json");

/// A run of a pull request from a fork's `main`, made from the example.
pub(in crate::actions::api) const FORK_RUN: &str =
    include_str!("../fixtures/fork-run.json");

/// The token a case's client signs in with unless a test says otherwise.
pub(in crate::actions::api) const TOKEN: &str = "run-token";

/// A port nothing listens on.
pub(super) fn dead_address() -> Result<String, String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    Ok(format!("http://127.0.0.1:{port}"))
}

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(in crate::actions::api) enum Failure {
    /// The client under test failed.
    #[error(transparent)]
    GitHub(#[from] GitHubError),
    /// A case's names were not valid.
    #[error(transparent)]
    Slug(#[from] SlugError),
    /// The shared client could not be built.
    #[error("the shared client could not be built: {0}")]
    Setup(String),
}

/// Runs an async case inside a bolero property on a multi-thread test.
pub(in crate::actions::api) struct Block;

impl Block {
    /// Drives `case` to completion from the property's sync closure.
    pub(in crate::actions::api) fn on<Case: Future>(
        case: Case,
    ) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}
