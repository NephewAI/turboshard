//! `PagingCase`, retries and redirects, against a mock.

use std::time::Duration;

mod calls;
mod groups;
mod mixed;
pub(super) mod mock_github;
mod newest;
mod paging;
mod refusals;
mod shifting;
mod transport;

/// The listing of the workflow every case asks about, below its repository.
const BUILD_RUNS: &str =
    "/actions/workflows/.github%2Fworkflows%2Fbuild.yml/runs";

/// The workflow file every case asks about.
const BUILD_FILE: &str = ".github/workflows/build.yml";

/// A deadline no case comes near.
pub(crate) const PATIENT: Duration = Duration::from_secs(30);
