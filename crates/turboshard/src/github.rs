//! The GitHub client, which calls GitHub's REST API through octocrab with
//! paging, deadlines and typed results.

use octocrab::Octocrab;
use turboshard_setups::{RepoOwner, RepoSlug, RepoZipball};

mod api_url;
mod archive;
mod deadline;
pub mod fleet;
mod github_error;
mod model;
mod paging;
pub mod recent;
mod runners;
mod runs;
mod segment;
mod session;
mod wire;

#[cfg(test)]
mod github_tests;

pub use api_url::ApiUrl;
pub use github_error::GitHubError;
pub use model::{NewestRuns, RunQuery, WorkflowRun};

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
}

impl std::fmt::Debug for GitHubClient {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("GitHub")
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}
