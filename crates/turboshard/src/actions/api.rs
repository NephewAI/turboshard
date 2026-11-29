//! GitHub's REST API over octocrab: paging and newtypes.

use octocrab::Octocrab;

mod archive;
mod error;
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

pub use error::GitHubError;
pub use ids::{
    ApiUrl, ApiUrlError, Branch, Deadline, EventName, GitRef, NameError,
    NewestRuns, Owner, RepoName, RepoSlug, RunAttempt, RunId, RunnerGroupName,
    RunnerLabel, RunnerName, SlugError, Token, WorkflowPath,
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
    /// The repository this run belongs to.
    repo: RepoSlug,
}

impl std::fmt::Debug for GitHub {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("GitHub")
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}
