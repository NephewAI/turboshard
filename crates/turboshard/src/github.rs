//! GitHub's REST API over octocrab: paging and newtypes.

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
mod tests;

pub use api_url::ApiUrl;
pub use github_error::GitHubError;
pub use model::{NewestRuns, RunQuery, WorkflowRun};

/// A repository's view of GitHub's REST API, signed in with one token.
#[derive(Clone)]
pub struct GitHubClient {
    /// octocrab's client, which holds the connection pool.
    octo: Octocrab,
    /// The repository this run belongs to.
    repo: RepoSlug,
}

impl std::fmt::Debug for GitHubClient {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("GitHub")
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}
