//! What the config says about a setup: the action to run, or the steps.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;
use std::str::FromStr;

use github_actions_models::workflow::job::Step;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use turboshard_plan::{CapName, EnvVar};

use crate::actions::api::{GitRef, Owner, RepoName};
use crate::environment::{InputName, InputValue};
use crate::readiness::EnvValue;

text_type!(
    /// A step's id, which `steps.<id>` reads.
    StepId
);

/// A setup capability's recipe, as the config holds it.
#[derive(Debug)]
pub struct Setup {
    /// The capability this sets up.
    pub capability: CapName,
    /// What runs.
    pub body: SetupBody,
    /// Setups that start before this one, beyond those whose outputs it reads.
    pub after: BTreeSet<CapName>,
}

/// What a setup runs.
#[derive(Debug)]
pub enum SetupBody {
    /// One action, run as a step whose id is the capability's name.
    Action(ActionUse),
    /// Workflow steps, written as a job holds them.
    Steps(Vec<Step>),
}

/// An action to run, with its inputs and env.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionUse {
    /// Which action.
    pub uses: ActionRef,
    /// Its inputs; values may hold `${{ }}`.
    pub with: BTreeMap<InputName, InputValue>,
    /// Env for the step; values may hold `${{ }}`.
    pub env: BTreeMap<EnvVar, EnvValue>,
}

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

/// A relative path inside the repository, with no `..`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepoPath(String);

/// A full 40-digit commit SHA, in lower case.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommitSha(String);

/// Why `uses` text isn't an action this runner can run from the config.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionRefError {
    /// A `docker://` image.
    #[error("`{text}` is a Docker action, which `run` can't run")]
    Docker {
        /// The `uses` text.
        text: StepId,
    },
    /// A remote action with no `@ref`.
    #[error("`{text}` has no `@<sha>`: pin it to a full commit SHA")]
    NoRef {
        /// The `uses` text.
        text: StepId,
    },
    /// A remote action pinned to a tag or branch.
    #[error("`{text}` isn't pinned to a full 40-digit commit SHA")]
    NotPinned {
        /// The `uses` text.
        text: StepId,
    },
    /// Not `$/dir` or `owner/repo[/dir]@sha`.
    #[error("`{text}` isn't `$/dir` or `owner/repo/dir@sha`")]
    Malformed {
        /// The `uses` text.
        text: StepId,
    },
    /// A path that leaves the repository.
    #[error("`{text}` leaves the repository")]
    Escapes {
        /// The `uses` text.
        text: StepId,
    },
}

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
            return Err(ActionRefError::Escapes {
                text: StepId::from(text),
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
    /// let sha = "55CC8345863C7CC4C66A329AEF4C66A329AE9F00".parse::<CommitSha>();
    /// assert_eq!(sha.unwrap().to_string(), "55cc8345863c7cc4c66a329aef4c66a329ae9f00");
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
        let path = parts.next().map(str::parse).transpose()?;
        Ok(Self::Remote {
            owner: Owner(owner.to_owned()),
            repo: RepoName(repo.to_owned()),
            path,
            at: GitRef(at.to_owned()),
        })
    }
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
    /// let remote: ActionRef = format!("actions/cache/restore@{sha}").parse().unwrap();
    /// assert_eq!(remote.to_string(), format!("actions/cache/restore@{sha}"));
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
