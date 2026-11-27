//! The newest runs of a workflow, from both listings, against a mock.

use std::time::Duration;

use super::Deadline;

mod listed;
mod outage;

/// The workflow every lookup asks about.
const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The runs listing of that workflow, below the repository.
const RUNS: &str = "/actions/workflows/.github%2Fworkflows%2Fci.yml/runs";

/// How long a lookup may take in all.
const BUDGET: Deadline = Deadline(Duration::from_millis(300));
