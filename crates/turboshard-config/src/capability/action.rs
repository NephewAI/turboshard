//! An action a setup or step uses: in the repository, or pinned to a commit.

use std::fmt;
use std::str::FromStr;

use std::path::{Component, Path};

use bolero_generator::TypeGenerator;
use gix_hash::ObjectId;

use crate::ActionRefError;

mod schema;

/// A local action, or a remote one pinned to a full commit SHA.
///
/// # Examples
///
/// ```
/// use turboshard_config::ActionRef;
///
/// let local: ActionRef = "$/.github/actions/postgres".parse().unwrap();
/// assert_eq!(local.to_string(), "$/.github/actions/postgres");
/// assert!("actions/cache@v4".parse::<ActionRef>().is_err());
/// assert!("$/../outside".parse::<ActionRef>().is_err());
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    TypeGenerator,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
pub enum ActionRef {
    /// A directory of the repository, written `$/path`.
    Local(#[generator(crate::generated_text::generate_text())] String),
    /// `owner/repo[/path]@sha`.
    Remote {
        /// The repository owner.
        #[generator(crate::generated_text::generate_text())]
        owner: String,
        /// The repository.
        #[generator(crate::generated_text::generate_text())]
        repo: String,
        /// A directory inside it.
        #[generator(crate::generated_text::generate_optional_text())]
        path: Option<String>,
        /// The commit.
        #[generator(crate::generated_text::generate_commit_sha())]
        sha: ObjectId,
    },
}

impl FromStr for ActionRef {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, ActionRefError> {
        let given = || text.to_owned();
        if let Some(path) = text.strip_prefix("$/") {
            return Self::parse_local_path(path).ok_or_else(|| {
                if path.is_empty() {
                    ActionRefError::Shape { given: given() }
                } else {
                    ActionRefError::Escapes { given: given() }
                }
            });
        }
        if text.starts_with("docker://") {
            return Err(ActionRefError::Docker { given: given() });
        }
        if let Some(rest) = text.strip_prefix("./") {
            return Err(ActionRefError::Relative {
                given: given(),
                rest: rest.to_owned(),
            });
        }
        Self::parse_remote_ref(text)
    }
}

impl ActionRef {
    /// Whether a path starts at a root or climbs out of its directory.
    #[must_use]
    pub fn is_outside_repository(path: &str) -> bool {
        let path = Path::new(path);
        path.has_root()
            || path.components().any(|part| part == Component::ParentDir)
    }

    /// A path inside the repository: not empty, and with no way out.
    fn parse_local_path(path: &str) -> Option<Self> {
        (!path.is_empty() && !Self::is_outside_repository(path))
            .then(|| Self::Local(path.to_owned()))
    }

    /// `owner/repo[/path]@sha`.
    fn parse_remote_ref(text: &str) -> Result<Self, ActionRefError> {
        let given = || text.to_owned();
        let (name, pin) = text
            .split_once('@')
            .ok_or_else(|| ActionRefError::Unpinned { given: given() })?;
        let sha =
            pin.parse::<ObjectId>()
                .map_err(|_| ActionRefError::NotASha {
                    given: given(),
                    pin: pin.to_owned(),
                })?;
        let mut parts = name.splitn(3, '/');
        let (owner, repo, path) = (parts.next(), parts.next(), parts.next());
        match (owner, repo) {
            (Some(owner), Some(repo))
                if !owner.is_empty() && !repo.is_empty() =>
            {
                Ok(Self::Remote {
                    owner: owner.to_owned(),
                    repo: repo.to_owned(),
                    path: path.map(str::to_owned),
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
                write!(f, "@{sha}")
            }
        }
    }
}

#[cfg(test)]
mod tests;
