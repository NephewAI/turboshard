//! Paging, retries, redirects and GitHub's own examples, against a mock.

use std::time::Duration;

use super::Deadline;

mod deadline;
mod debug;
mod examples;
mod groups;
mod headers;
mod mixed;
mod newest;
mod paging;
mod quota;
mod redirect;
mod refusals;
mod served;
mod shifting;
mod single;
mod size;
mod streamed;
pub(super) mod support;

/// The listing of the workflow every case asks about, below its repository.
const BUILD_RUNS: &str =
    "/actions/workflows/.github%2Fworkflows%2Fbuild.yml/runs";

/// A deadline no case comes near.
const PATIENT: Deadline = Deadline(Duration::from_secs(30));
