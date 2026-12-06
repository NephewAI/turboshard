//! GitHub's REST API over octocrab: paging and newtypes.

use octocrab::Octocrab;

mod archive;
mod github_error;
pub mod fleet;
mod ids;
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

pub use github_error::GitHubError;
pub use ids::{
    ApiToken, ApiUrl, ApiUrlError, CallDeadline, NewestRuns, RunAttempt, RunId,
    WorkflowPath,
};
pub use model::{
    RunQuery, RunStatus, RunnerActivity, RunnerPresence, RunnerRecord,
    RunnerState, UpdatedAt, WorkflowRun,
};
pub use turboshard_setups::{
    NameError, RepoName, RepoOwner, RepoSlug, RepoZipball, SlugError,
};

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
