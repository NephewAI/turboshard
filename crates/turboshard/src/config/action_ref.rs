//! An action a setup or step uses: in the repository, or pinned to a commit.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, produce};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::text::{ActionPath, RemoteOwner, RemoteRepo, RepoPath};

/// A full commit SHA, 40 hex digits.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct CommitSha(
    #[generator(
        produce::<String>().with().chars('a'..='f').len(40usize..=40)
    )]
    pub String,
);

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

/// A `uses` that isn't a local action or a pinned remote one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionRefError {
    /// A Docker image.
    #[error(
        "`{given}` is a Docker action, which turboshard can't run; use a composite or JavaScript action"
    )]
    Docker {
        /// What was written.
        given: ActionPath,
    },
    /// A path relative to the workspace.
    #[error(
        "`{given}` is a path, but local actions are written from the repository root; write `$/{rest}`"
    )]
    Relative {
        /// What was written.
        given: ActionPath,
        /// The path without its dot.
        rest: ActionPath,
    },
    /// No `@`.
    #[error(
        "`{given}` has no `@<sha>`; pin the action to a full 40-digit commit SHA"
    )]
    Unpinned {
        /// What was written.
        given: ActionPath,
    },
    /// A ref that isn't a SHA.
    #[error(
        "`{given}` is pinned to `{pin}`, not a full 40-digit commit SHA; a tag or branch can move"
    )]
    NotASha {
        /// What was written.
        given: ActionPath,
        /// What follows the `@`.
        pin: ActionPath,
    },
    /// Not `owner/repo`.
    #[error("`{given}` isn't `$/path` or `owner/repo[/path]@<sha>`")]
    Shape {
        /// What was written.
        given: ActionPath,
    },
}

impl FromStr for CommitSha {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let hex = text.chars().all(|digit| digit.is_ascii_hexdigit());
        (text.len() == 40 && hex)
            .then(|| Self(text.to_ascii_lowercase()))
            .ok_or(())
    }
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

impl Serialize for ActionRef {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ActionRef {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let text = String::deserialize(de)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for ActionRef {
    fn schema_name() -> Cow<'static, str> {
        "ActionRef".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "`$/path` in the repository, or `owner/repo[/path]@<40-digit commit sha>`",
            "pattern": "^(\\$/[^@\\s]+|[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[^@\\s]+)?@[0-9a-fA-F]{40})$"
        })
    }
}
