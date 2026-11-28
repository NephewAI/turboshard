//! An action: in the repository, or pinned in another.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{ActionRefError, CommitSha, RepoPath, Target};
use crate::actions::api::{GitRef, Owner, RepoName};

/// An action: in the repository, or pinned in another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionRef {
    /// A directory of the repository, written `$/dir` in the config.
    Local(RepoPath),
    /// `owner/repo/path@sha`, at a full commit.
    Remote {
        /// Who owns the repository.
        owner: Owner,
        /// The repository.
        repo: RepoName,
        /// The action's directory in it; none for the root.
        path: Option<RepoPath>,
        /// The commit it is pinned to.
        sha: CommitSha,
    },
}

impl FromStr for ActionRef {
    type Err = ActionRefError;

    /// Reads `$/dir` or `owner/repo/dir@<40-digit sha>`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::setups::ActionRef;
    ///
    /// let local: ActionRef = "$/.github/actions/postgres".parse().unwrap();
    /// assert!(matches!(local, ActionRef::Local(_)));
    /// let sha = "55cc8345863c7cc4c66a329aef4c66a329ae9f00";
    /// let text = format!("actions/cache/restore@{sha}");
    /// let remote: ActionRef = text.parse().unwrap();
    /// assert_eq!(remote.to_string(), text);
    /// assert!("actions/cache@v4".parse::<ActionRef>().is_err());
    /// ```
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.parse::<Target>()? {
            Target::Local(path) => Ok(Self::Local(path)),
            Target::Remote {
                owner,
                repo,
                path,
                at,
            } => Ok(Self::Remote {
                owner,
                repo,
                path,
                sha: at.0.parse()?,
            }),
        }
    }
}

impl fmt::Display for ActionRef {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(path) => write!(out, "$/{path}"),
            Self::Remote {
                owner,
                repo,
                path,
                sha,
            } => {
                write!(out, "{owner}/{repo}")?;
                if let Some(path) = path {
                    write!(out, "/{path}")?;
                }
                write!(out, "@{sha}")
            }
        }
    }
}

impl From<&ActionRef> for Target {
    fn from(action: &ActionRef) -> Self {
        match action {
            ActionRef::Local(path) => Self::Local(path.clone()),
            ActionRef::Remote {
                owner,
                repo,
                path,
                sha,
            } => Self::Remote {
                owner: owner.clone(),
                repo: repo.clone(),
                path: path.clone(),
                at: GitRef(sha.to_string()),
            },
        }
    }
}

impl Serialize for ActionRef {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ActionRef {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let text = String::deserialize(input)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests;
