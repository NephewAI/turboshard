//! The newest runs of a workflow, from both listings, against a mock.

use std::time::Duration;

mod listed;
mod outage;

/// The workflow file that every lookup asks about.
const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The path of the runs listing of that workflow, below the repository's path.
const RUNS: &str = "/actions/workflows/.github%2Fworkflows%2Fci.yml/runs";

/// How long a lookup may take in all, as a deadline.
const BUDGET: Duration = Duration::from_millis(300);
