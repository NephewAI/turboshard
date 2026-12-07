//! Probes against a mock: each fleet's token, its failure and its deadline.

mod failures;
mod tokens;

/// The path of the repository's runner listing, below the repository's path.
const REPO_RUNNERS: &str = "/actions/runners";

/// The path of an organization's runner group listing, below the organization's
/// path.
const GROUPS: &str = "/actions/runner-groups";

/// The path of the runner listing of the example's first group, below the
/// organization's path.
const GROUP_RUNNERS: &str = "/actions/runner-groups/1/runners";
