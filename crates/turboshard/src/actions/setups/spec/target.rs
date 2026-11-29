//! Where a `uses` points, whatever its ref.

use std::str::FromStr;

use crate::actions::api::{GitRef, Owner, RepoName};
use crate::config::{ActionPath, ActionRefError, RepoPath};

/// Where a `uses` points, whatever its ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    /// A directory of the repository.
    Local(RepoPath),
    /// A repository's directory at a ref.
    Remote {
        /// Who owns it.
        owner: Owner,
        /// Its name.
        repo: RepoName,
        /// The action's directory.
        path: Option<ActionPath>,
        /// The commit, tag or branch.
        at: GitRef,
    },
}

/// The `owner/repo[/dir]` of a remote action.
struct Slug {
    /// Who owns it.
    owner: Owner,
    /// Its name.
    repo: RepoName,
    /// The action's directory.
    path: Option<ActionPath>,
}

impl FromStr for Slug {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let given = || ActionPath::from(text);
        let shape = || ActionRefError::Shape { given: given() };
        let mut parts = text.splitn(3, '/');
        let (Some(owner), Some(repo)) = (parts.next(), parts.next()) else {
            return Err(shape());
        };
        let path = parts.next();
        if path.is_some_and(RepoPath::escapes) {
            return Err(ActionRefError::Escapes { given: given() });
        }
        Ok(Self {
            owner: owner.parse().map_err(|_| shape())?,
            repo: repo.parse().map_err(|_| shape())?,
            path: path.map(ActionPath::from),
        })
    }
}

impl FromStr for Target {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        let given = ActionPath::from(text);
        if text.starts_with("docker://") {
            return Err(ActionRefError::Docker { given });
        }
        let local = text.strip_prefix("$/").or(text.strip_prefix("./"));
        let Some(local) = local else {
            return Self::remote(text);
        };
        let path = local.trim_end_matches('/');
        if path.is_empty() {
            Err(ActionRefError::Shape { given })
        } else if RepoPath::escapes(path) {
            Err(ActionRefError::Escapes { given })
        } else {
            Ok(Self::Local(RepoPath::from(path)))
        }
    }
}

impl Target {
    /// Reads `owner/repo[/dir]@ref`.
    fn remote(text: &str) -> Result<Self, ActionRefError> {
        let given = || ActionPath::from(text);
        let (slug, at) = text
            .rsplit_once('@')
            .ok_or_else(|| ActionRefError::Unpinned { given: given() })?;
        let Slug { owner, repo, path } = slug.parse()?;
        if at.is_empty() {
            return Err(ActionRefError::Shape { given: given() });
        }
        Ok(Self::Remote {
            owner,
            repo,
            path,
            at: GitRef(at.to_owned()),
        })
    }
}
