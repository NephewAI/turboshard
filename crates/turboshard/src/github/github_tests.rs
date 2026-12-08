//! The GitHub client's calls, retries, paging and redirects, against a mock.

use std::time::Duration;

mod calls;
pub(crate) mod helpers;
mod runners;
mod runs;

/// The listing of the workflow every case asks about, below its repository.
const BUILD_RUNS: &str =
    "/actions/workflows/.github%2Fworkflows%2Fbuild.yml/runs";

/// The workflow file every case asks about.
const BUILD_FILE: &str = ".github/workflows/build.yml";

/// A deadline no case comes near.
pub(crate) const PATIENT: Duration = Duration::from_secs(30);
