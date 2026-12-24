//! The GitHub client, which calls GitHub's REST API through octocrab with
//! paging, deadlines and typed results.

use std::sync::Arc;

use octocrab::Octocrab;
use tokio::sync::OnceCell;
use turboshard_setups::{RepoSlug, RepoZipball};

mod archive;
mod deadline;
pub mod fleet;
mod github_error;
mod model;
mod paging;
mod pulls;
mod queued;
pub mod recent;
mod runners;
mod runs;
mod segment;
mod session;
mod wire;

#[cfg(test)]
mod github_tests;

pub use github_error::GitHubError;
pub use model::{NewestRuns, PullNumber, RunQuery, WorkflowRun};

/// # GitHub REST Client
///
/// A client for one repository's view of GitHub's REST API, signed in with one
/// token. Cloning it shares the connection pool.
#[derive(Clone)]
pub struct GitHubClient {
    /// The octocrab client, which holds the connection pool.
    octo: Octocrab,
    /// The repository that this workflow run belongs to.
    repo: RepoSlug,
    /// The organization's runner groups, listed once for every probe that
    /// shares this client's token.
    groups: Arc<OnceCell<Vec<wire::WireGroup>>>,
}

impl std::fmt::Debug for GitHubClient {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("GitHub")
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}
