//! `PagingCase`, retries, redirects and GitHub's own examples, against a mock.

use std::time::Duration;

use super::CallDeadline;

mod calls;
mod examples;
mod groups;
mod mixed;
mod newest;
mod paging;
mod refusals;
mod served;
mod shifting;
pub(super) mod support;
mod transport;

/// The listing of the workflow every case asks about, below its repository.
const BUILD_RUNS: &str =
    "/actions/workflows/.github%2Fworkflows%2Fbuild.yml/runs";

/// The workflow file every case asks about.
const BUILD_FILE: &str = ".github/workflows/build.yml";

/// A deadline no case comes near.
const PATIENT: CallDeadline = CallDeadline(Duration::from_secs(30));
