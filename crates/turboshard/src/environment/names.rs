//! The names and ids a run carries.

use std::str::FromStr;

use bolero_generator::TypeGenerator;

text_type!(
    /// The name of an environment variable.
    VarName
);

text_type!(
    /// The value of an environment variable.
    VarValue
);

text_type!(
    /// Why a variable's value was refused.
    Reason
);

text_type!(
    /// The repository as `owner/name`.
    Repository
);

text_type!(
    /// The GitHub API's base URL.
    ApiUrl
);

text_type!(
    /// The GitHub server's base URL.
    ServerUrl
);

text_type!(
    /// The workflow ref, such as `o/r/.github/workflows/ci.yml@refs/heads/x`.
    WorkflowRef
);

text_type!(
    /// The event that triggered the run, such as `pull_request`.
    EventName
);

text_type!(
    /// The commit the run is for.
    Sha
);

text_type!(
    /// The full ref that triggered the run, such as `refs/pull/7/merge`.
    GitRef
);

text_type!(
    /// The short ref name, such as `main` or `7/merge`.
    RefName
);

text_type!(
    /// The source branch of a pull request; empty on other events.
    HeadRef
);

text_type!(
    /// The base branch of a pull request; empty on other events.
    BaseRef
);

text_type!(
    /// The user or app that started the run, such as `octocat`.
    Actor
);

text_type!(
    /// The owner of the repository, such as `octocat`.
    RepoOwner
);

text_type!(
    /// The id of the job in the workflow.
    JobId
);

text_type!(
    /// The workflow's name, or its path when it has none.
    WorkflowName
);

text_type!(
    /// The runner's name.
    RunnerName
);

text_type!(
    /// What `TURBOSHARD_NO_MATCHING_BUILD` holds: the pinned turbo, or `range`.
    NoMatchingBuild
);

/// The workflow run's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct RunId(pub u64);

/// The run's number in its workflow, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct RunNumber(pub u64);

/// How many times the run has been attempted, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct RunAttempt(pub u32);

impl FromStr for RunId {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl FromStr for RunNumber {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl FromStr for RunAttempt {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}
