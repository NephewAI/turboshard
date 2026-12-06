//! Where a `uses` points, whatever its ref.

use std::fmt;

use github_actions_models::common::{LocalUses, RepositoryUses, Uses};

use crate::fetch::{RepoName, RepoOwner};
use turboshard_config::{ActionRef, ActionRefError};

/// Where a `uses` points, whatever its ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ActionTarget {
    /// A directory of the repository.
    Local(String),
    /// A repository's directory at a ref.
    Remote {
        /// Who owns it.
        owner: RepoOwner,
        /// Its name.
        repo: RepoName,
        /// The action's directory.
        path: Option<String>,
        /// The commit, tag or branch.
        at: String,
    },
}

impl TryFrom<&Uses> for ActionTarget {
    type Error = ActionRefError;

    fn try_from(uses: &Uses) -> Result<Self, Self::Error> {
        match uses {
            Uses::Docker(image) => Err(ActionRefError::Docker {
                given: format!("docker://{}", image.raw()),
            }),
            Uses::Local(local) => Self::read_local(local),
            Uses::Repository(remote) => Self::read_remote(remote),
        }
    }
}

impl ActionTarget {
    /// The directory of the repository, which must be inside it.
    fn read_local(local: &LocalUses) -> Result<Self, ActionRefError> {
        let given = || local.raw().to_owned();
        local
            .raw()
            .split_once('/')
            .map(|(_, path)| path.trim_end_matches('/'))
            .filter(|path| !path.is_empty())
            .ok_or_else(|| ActionRefError::Shape { given: given() })
            .and_then(|path| {
                (!ActionRef::is_outside_repository(path))
                    .then(|| Self::Local(path.to_owned()))
                    .ok_or_else(|| ActionRefError::Escapes { given: given() })
            })
    }

    /// The repository action, whose names and ref must be there.
    fn read_remote(remote: &RepositoryUses) -> Result<Self, ActionRefError> {
        let given = || remote.raw().to_owned();
        let shape = || ActionRefError::Shape { given: given() };
        let path = remote.subpath();
        if path.is_some_and(ActionRef::is_outside_repository) {
            return Err(ActionRefError::Escapes { given: given() });
        }
        Ok(Self::Remote {
            owner: remote.owner().parse().map_err(|_| shape())?,
            repo: remote.repo().parse().map_err(|_| shape())?,
            path: path.map(str::to_owned),
            at: Some(remote.git_ref())
                .filter(|at| !at.is_empty())
                .map(str::to_owned)
                .ok_or_else(shape)?,
        })
    }
}

impl fmt::Display for ActionTarget {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(path) => write!(out, "$/{path}"),
            Self::Remote {
                owner,
                repo,
                path,
                at,
            } => {
                let dir = path.iter().map(|dir| format!("/{dir}"));
                write!(out, "{owner}/{repo}{}@{at}", dir.collect::<String>())
            }
        }
    }
}

#[cfg(test)]
mod tests;
