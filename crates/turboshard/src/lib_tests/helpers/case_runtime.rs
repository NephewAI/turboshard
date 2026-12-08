//! The runtime that a scenario drives its async cases on.

use std::future::Future;
use std::io;
use std::sync::LazyLock;

use tokio::runtime::Runtime;

/// The runtime that every case of this process runs on, built on first use.
static SHARED_RUNTIME: LazyLock<io::Result<Runtime>> =
    LazyLock::new(Runtime::new);

/// # Run Case On Runtime
///
/// Drives an async case to completion from a synchronous test on a runtime
/// that all the cases of the process share.
pub(crate) fn run_case_on_runtime<Case: Future>(
    case: Case,
) -> io::Result<Case::Output> {
    SHARED_RUNTIME
        .as_ref()
        .map(|runtime| runtime.block_on(case))
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
}
