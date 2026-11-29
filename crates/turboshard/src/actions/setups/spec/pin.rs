//! A path in the repository and a pinned commit.

use std::fmt;
use std::path::Path;
use std::str::FromStr;

use super::{ActionRefError, StepId};
use crate::environment::Reason;

/// A relative path inside the repository, with no `..`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepoPath(String);

/// A full 40-digit commit SHA, in lower case.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommitSha(String);

impl RepoPath {
    /// The path, relative to the repository's root.
    #[must_use]
    pub fn path(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl FromStr for RepoPath {
    type Err = ActionRefError;

    /// Reads a relative path, dropping a leading `./` and trailing `/`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::setups::RepoPath;
    ///
    /// let path: RepoPath = ".github/actions/post/".parse().unwrap();
    /// assert_eq!(path.to_string(), ".github/actions/post");
    /// assert!("../outside".parse::<RepoPath>().is_err());
    /// assert!("/etc".parse::<RepoPath>().is_err());
    /// ```
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let trimmed = text.trim_end_matches('/');
        let trimmed = trimmed.strip_prefix("./").unwrap_or(trimmed);
        let escapes = trimmed.starts_with('/')
            || trimmed.split('/').any(|part| part == "..");
        if escapes {
            return Err(ActionRefError::Invalid {
                text: StepId::from(text),
                reason: Reason::from("leaves the repository"),
            });
        }
        Ok(Self(trimmed.to_owned()))
    }
}

impl fmt::Display for RepoPath {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

impl FromStr for CommitSha {
    type Err = ActionRefError;

    /// Reads exactly 40 hex digits.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::setups::CommitSha;
    ///
    /// let upper = "55CC8345863C7CC4C66A329AEF4C66A329AE9F00";
    /// let sha = upper.parse::<CommitSha>().unwrap();
    /// assert_eq!(sha.to_string(), upper.to_lowercase());
    /// assert!("v4".parse::<CommitSha>().is_err());
    /// ```
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let full =
            text.len() == 40 && text.chars().all(|c| c.is_ascii_hexdigit());
        if full {
            Ok(Self(text.to_ascii_lowercase()))
        } else {
            Err(ActionRefError::NotPinned {
                text: StepId::from(text),
            })
        }
    }
}

impl fmt::Display for CommitSha {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}
