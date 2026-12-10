//! The reference to an action that a setup step uses: a repository path or a
//! remote action pinned to a commit.

use std::fmt;
use std::str::FromStr;

use std::path::{Component, Path};

use bolero_generator::TypeGenerator;
use gix_hash::ObjectId;

use crate::ActionRefError;

mod schema;

/// # Action Reference
///
/// Names an action that a step runs: either a directory of this repository or a
/// remote action pinned to a full 40-digit commit SHA.
///
/// # Examples
///
/// ```
/// use turboshard_config::ActionRef;
///
/// let local: ActionRef = "./.github/actions/postgres".parse().unwrap();
/// assert_eq!(local.to_string(), "./.github/actions/postgres");
/// let dollar: ActionRef = "$/.github/actions/postgres".parse().unwrap();
/// assert_eq!(dollar, local);
/// assert!("actions/cache@v4".parse::<ActionRef>().is_err());
/// let root: ActionRef = "./".parse().unwrap();
/// assert_eq!(root, ActionRef::Local(String::new()));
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
    /// An action in a directory of the workspace, written `./path` as in a
    /// workflow (`$/path` reads the same), or the workspace root when the path
    /// is empty.
    Local(#[generator(crate::generated_text::generate_text())] String),
    /// A remote action, written `owner/repo[/path]@sha`.
    Remote {
        /// The GitHub user or organization that owns the action's repository.
        #[generator(crate::generated_text::generate_text())]
        owner: String,
        /// The name of the action's repository.
        #[generator(crate::generated_text::generate_text())]
        repo: String,
        /// The directory of the action inside the repository; `None` means the
        /// repository root.
        #[generator(crate::generated_text::generate_optional_text())]
        path: Option<String>,
        /// The commit that the action is pinned to.
        #[generator(crate::generated_text::generate_commit_sha())]
        sha: ObjectId,
    },
}

impl FromStr for ActionRef {
    type Err = ActionRefError;

    fn from_str(text: &str) -> Result<Self, ActionRefError> {
        let given = || text.to_owned();
        if let Some(path) =
            text.strip_prefix("./").or_else(|| text.strip_prefix("$/"))
        {
            return Ok(Self::Local(path.to_owned()));
        }
        if text.starts_with("docker://") {
            return Err(ActionRefError::Docker { given: given() });
        }
        Self::parse_remote_ref(text)
    }
}

impl ActionRef {
    /// # Path Leaves Repository
    ///
    /// Returns whether a path starts at a filesystem root or climbs out of its
    /// directory with `..`.
    #[must_use]
    pub fn is_outside_repository(path: &str) -> bool {
        let path = Path::new(path);
        path.has_root()
            || path.components().any(|part| part == Component::ParentDir)
    }

    /// Parses a remote action reference of the form `owner/repo[/path]@sha`.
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
            Self::Local(path) => write!(f, "./{path}"),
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
mod action_tests;
