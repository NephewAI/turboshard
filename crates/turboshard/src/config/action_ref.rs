//! An action a setup or step uses: in the repository, or pinned to a commit.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use super::text::{ActionPath, RemoteOwner, RemoteRepo, RepoPath};

mod error;
mod sha;
mod wire;

pub use error::ActionRefError;
pub use sha::CommitSha;

/// A local action, or a remote one pinned to a full commit SHA.
///
/// # Examples
///
/// ```
/// use turboshard::config::ActionRef;
///
/// let local: ActionRef = "$/.github/actions/postgres".parse().unwrap();
/// assert_eq!(local.to_string(), "$/.github/actions/postgres");
/// assert!("actions/cache@v4".parse::<ActionRef>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum ActionRef {
    /// A directory of the repository, written `$/path`.
    Local(RepoPath),
    /// `owner/repo[/path]@sha`.
    Remote {
        /// The repository owner.
        owner: RemoteOwner,
        /// The repository.
        repo: RemoteRepo,
        /// A directory inside it.
        path: Option<ActionPath>,
        /// The commit.
        sha: CommitSha,
    },
}

impl FromStr for ActionRef {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, ActionRefError> {
        let given = || ActionPath::from(text);
        if let Some(path) = text.strip_prefix("$/") {
            let empty = path.is_empty();
            return if empty {
                Err(ActionRefError::Shape { given: given() })
            } else {
                Ok(Self::Local(RepoPath::from(path)))
            };
        }
        if text.starts_with("docker://") {
            return Err(ActionRefError::Docker { given: given() });
        }
        if let Some(rest) = text.strip_prefix("./") {
            return Err(ActionRefError::Relative {
                given: given(),
                rest: ActionPath::from(rest),
            });
        }
        Self::remote(text)
    }
}

impl ActionRef {
    /// `owner/repo[/path]@sha`.
    fn remote(text: &str) -> Result<Self, ActionRefError> {
        let given = || ActionPath::from(text);
        let (name, pin) = text
            .split_once('@')
            .ok_or_else(|| ActionRefError::Unpinned { given: given() })?;
        let sha =
            pin.parse::<CommitSha>()
                .map_err(|()| ActionRefError::NotASha {
                    given: given(),
                    pin: ActionPath::from(pin),
                })?;
        let mut parts = name.splitn(3, '/');
        let (owner, repo, path) = (parts.next(), parts.next(), parts.next());
        match (owner, repo) {
            (Some(owner), Some(repo))
                if !owner.is_empty() && !repo.is_empty() =>
            {
                Ok(Self::Remote {
                    owner: RemoteOwner::from(owner),
                    repo: RemoteRepo::from(repo),
                    path: path.map(ActionPath::from),
                    sha,
                })
            }
            _ => Err(ActionRefError::Shape { given: given() }),
        }
    }
}

impl fmt::Display for ActionRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(path) => write!(f, "$/{path}"),
            Self::Remote {
                owner,
                repo,
                path,
                sha,
            } => {
                write!(f, "{owner}/{repo}")?;
                if let Some(path) = path {
                    write!(f, "/{path}")?;
                }
                write!(f, "@{}", sha.0)
            }
        }
    }
}
