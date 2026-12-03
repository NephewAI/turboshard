//! Where a `uses` points, whatever its ref.

use std::str::FromStr;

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

/// The `owner/repo[/dir]` of a remote action.
struct ActionSlug {
    /// Who owns it.
    owner: RepoOwner,
    /// Its name.
    repo: RepoName,
    /// The action's directory.
    path: Option<String>,
}

impl FromStr for ActionSlug {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let given = || text.to_owned();
        let shape = || ActionRefError::Shape { given: given() };
        let mut parts = text.splitn(3, '/');
        let (Some(owner), Some(repo)) = (parts.next(), parts.next()) else {
            return Err(shape());
        };
        let path = parts.next();
        if path.is_some_and(ActionRef::is_outside_repository) {
            return Err(ActionRefError::Escapes { given: given() });
        }
        Ok(Self {
            owner: owner.parse().map_err(|_| shape())?,
            repo: repo.parse().map_err(|_| shape())?,
            path: path.map(str::to_owned),
        })
    }
}

impl FromStr for ActionTarget {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        let given = text.to_owned();
        if text.starts_with("docker://") {
            return Err(ActionRefError::Docker { given });
        }
        let local = text.strip_prefix("$/").or(text.strip_prefix("./"));
        let Some(local) = local else {
            return Self::parse_remote(text);
        };
        let path = local.trim_end_matches('/');
        if path.is_empty() {
            Err(ActionRefError::Shape { given })
        } else if ActionRef::is_outside_repository(path) {
            Err(ActionRefError::Escapes { given })
        } else {
            Ok(Self::Local(path.to_owned()))
        }
    }
}

impl ActionTarget {
    /// Reads `owner/repo[/dir]@ref`.
    fn parse_remote(text: &str) -> Result<Self, ActionRefError> {
        let given = || text.to_owned();
        let (slug, at) = text
            .rsplit_once('@')
            .ok_or_else(|| ActionRefError::Unpinned { given: given() })?;
        let ActionSlug { owner, repo, path } = slug.parse()?;
        if at.is_empty() {
            return Err(ActionRefError::Shape { given: given() });
        }
        Ok(Self::Remote {
            owner,
            repo,
            path,
            at: at.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests;
