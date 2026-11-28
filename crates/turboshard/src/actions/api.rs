//! GitHub's REST API over octocrab: retries, paging and newtypes.

use octocrab::Octocrab;

mod archive;
mod client;
mod error;
pub mod fleet;
mod ids;
mod limit;
mod model;
mod paging;
pub mod recent;
mod refused;
mod request;
mod runners;
mod runs;
mod segment;
mod session;
mod wire;

#[cfg(test)]
mod tests;

pub use error::{BodyError, GitHubError};
pub use ids::{
    ApiUrl, ApiUrlError, BackoffStart, Branch, Deadline, EventName, GitRef,
    HttpStatus, NameError, NewestRuns, Owner, RepoName, RepoSlug, RetryAfter,
    RunAttempt, RunId, RunnerGroupName, RunnerLabel, RunnerName, SlugError,
    Token, WorkflowPath,
};
pub use model::{
    Activity, Presence, RunQuery, RunStatus, Runner, RunnerState, UpdatedAt,
    WorkflowRun, Zipball,
};

/// A repository's view of GitHub's REST API, signed in with one token.
#[derive(Clone)]
pub struct GitHub {
    /// octocrab's client, which holds the connection pool.
    octo: Octocrab,
    /// Whether the host refused the last connection.
    reach: client::Reachability,
    /// The repository this run belongs to.
    repo: RepoSlug,
    /// The first wait between retries.
    backoff: BackoffStart,
}

impl std::fmt::Debug for GitHub {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("GitHub")
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}
