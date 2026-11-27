//! The names and numbers GitHub's API speaks in, each its own type.

use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use thiserror::Error;
use url::Url;

/// Declares string newtypes that print as the string they hold.
macro_rules! string_newtypes {
    ($($(#[$meta:meta])* $name:ident;)*) => {$(
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub String);

        impl fmt::Display for $name {
            fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str(&self.0)
            }
        }
    )*};
}

string_newtypes! {
    /// A user or organization that owns repositories and runner groups.
    Owner;
    /// A repository's name, without its owner.
    RepoName;
    /// The name of an organization's runner group.
    RunnerGroupName;
    /// A label a runner carries, such as `self-hosted`.
    RunnerLabel;
    /// The name a runner registered under.
    RunnerName;
    /// A branch name.
    Branch;
    /// A commit's full SHA or any other ref GitHub resolves.
    GitRef;
    /// The event that started a workflow run, such as `push`.
    EventName;
}

/// A repository's owner and name.
///
/// # Examples
///
/// ```
/// use turboshard::actions::api::RepoSlug;
///
/// let slug: RepoSlug = "nephewai/turboshard".parse().unwrap();
/// assert_eq!(slug.owner.0, "nephewai");
/// assert!("turboshard".parse::<RepoSlug>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RepoSlug {
    /// Who owns the repository.
    pub owner: Owner,
    /// The repository's own name.
    pub name: RepoName,
}

/// What `owner/name` failed to parse as.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("a repository is `owner/name`, not `{0}`")]
pub struct SlugError(String);

impl FromStr for RepoSlug {
    type Err = SlugError;

    fn from_str(text: &str) -> Result<Self, SlugError> {
        match text.split_once('/') {
            Some((owner, name))
                if !owner.is_empty()
                    && !name.is_empty()
                    && !name.contains('/') =>
            {
                Ok(Self {
                    owner: Owner(owner.to_owned()),
                    name: RepoName(name.to_owned()),
                })
            }
            _ => Err(SlugError(text.to_owned())),
        }
    }
}

impl fmt::Display for RepoSlug {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}/{}", self.owner, self.name)
    }
}

/// A workflow file's path in its repository, without any `@ref` suffix.
///
/// # Examples
///
/// ```
/// use turboshard::actions::api::WorkflowPath;
///
/// let path: WorkflowPath = ".github/workflows/ci.yml@refs/heads/main".parse().unwrap();
/// assert_eq!(path.0, ".github/workflows/ci.yml");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct WorkflowPath(pub String);

impl FromStr for WorkflowPath {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Infallible> {
        let path = text.split_once('@').map_or(text, |(path, _)| path);
        Ok(Self(path.to_owned()))
    }
}

/// A token GitHub accepts as a bearer; it never prints.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(pub String);

impl fmt::Debug for Token {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Token(..)")
    }
}

/// The number GitHub gives a workflow run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunId(pub u64);

/// Which attempt of a workflow run, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunAttempt(pub u32);

/// How many of the newest matching runs a listing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewestRuns(pub u8);

/// The address of GitHub's REST API, or of an Enterprise server's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiUrl(pub Url);

impl FromStr for ApiUrl {
    type Err = url::ParseError;

    fn from_str(text: &str) -> Result<Self, url::ParseError> {
        text.parse().map(Self)
    }
}

/// How long a call may take before the caller gives up on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Deadline(pub Duration);

/// The first wait between retries; each later one doubles it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackoffStart(pub Duration);

impl BackoffStart {
    /// What requests to GitHub wait in production.
    pub const PRODUCTION: Self = Self(Duration::from_secs(1));

    /// No wait, for tests that cannot sleep.
    pub const NONE: Self = Self(Duration::ZERO);
}

/// How long GitHub asked a client to wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryAfter(pub Duration);

/// The status code of a response GitHub refused with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpStatus(pub u16);

impl fmt::Display for HttpStatus {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.0)
    }
}
