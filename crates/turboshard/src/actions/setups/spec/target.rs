//! Where a `uses` points, whatever its ref.

use std::str::FromStr;

use super::{ActionRefError, RepoPath, StepId};
use crate::actions::api::{GitRef, Owner, RepoName};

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
        path: Option<RepoPath>,
        /// The commit, tag or branch.
        at: GitRef,
    },
}

impl FromStr for Target {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        if text.starts_with("docker://") {
            return Err(ActionRefError::Docker {
                text: StepId::from(text),
            });
        }
        if let Some(local) = text.strip_prefix("$/").or(text.strip_prefix("./"))
        {
            return local.parse().map(Self::Local);
        }
        Self::remote(text)
    }
}

impl Target {
    /// Reads `owner/repo[/dir]@ref`.
    fn remote(text: &str) -> Result<Self, ActionRefError> {
        let bad = || ActionRefError::Malformed {
            text: StepId::from(text),
        };
        let (slug, at) =
            text.rsplit_once('@').ok_or(ActionRefError::NoRef {
                text: StepId::from(text),
            })?;
        let mut parts = slug.splitn(3, '/');
        let (Some(owner), Some(repo)) = (parts.next(), parts.next()) else {
            return Err(bad());
        };
        if owner.is_empty() || repo.is_empty() || at.is_empty() {
            return Err(bad());
        }
        let name = |_| ActionRefError::BadName {
            text: StepId::from(text),
        };
        let path = parts.next().map(str::parse).transpose()?;
        Ok(Self::Remote {
            owner: owner.parse().map_err(name)?,
            repo: repo.parse().map_err(name)?,
            path,
            at: GitRef(at.to_owned()),
        })
    }
}
