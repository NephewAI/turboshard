//! The names and numbers GitHub's API speaks in, each its own type.

use std::fmt;
use std::future::Future;
use std::time::Duration;

use tokio::time::timeout;

use super::GitHubError;

mod address;
mod names;

pub use address::{ApiUrl, ApiUrlError};
pub use names::{NameError, Owner, RepoName, RepoSlug, SlugError};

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

/// A workflow file's path in its repository, like `.github/workflows/ci.yml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkflowPath(pub String);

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

/// How long a call may take before the caller gives up on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Deadline(pub Duration);

impl Deadline {
    /// Runs `call`, or fails with `TimedOut` once the deadline passes.
    pub(super) async fn run<T>(
        self,
        call: impl Future<Output = Result<T, GitHubError>>,
    ) -> Result<T, GitHubError> {
        timeout(self.0, call)
            .await
            .map_err(|_| GitHubError::TimedOut(self))?
    }
}

#[cfg(test)]
mod tests;
