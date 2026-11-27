//! Probes against a mock: each fleet's token, its failure and its deadline.

mod failures;
mod tokens;

/// The repository's runners, below its path.
const REPO_RUNNERS: &str = "/actions/runners";

/// An organization's runner groups, below its path.
const GROUPS: &str = "/actions/runner-groups";

/// The runners of the example's first group, below the organization's path.
const GROUP_RUNNERS: &str = "/actions/runner-groups/1/runners";
