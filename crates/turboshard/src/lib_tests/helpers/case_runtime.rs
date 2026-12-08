//! The runtimes that a property drives its async cases on.

use std::future::Future;
use std::io;
use std::sync::LazyLock;

use tokio::runtime::{Handle, Runtime};

/// The runtime that every case of this process runs on, built on first use.
static SHARED_RUNTIME: LazyLock<io::Result<Runtime>> =
    LazyLock::new(Runtime::new);

/// # Block On Case
///
/// Drives an async case to completion from the synchronous closure of a bolero
/// property that a multi-thread `tokio::test` runs.
pub(crate) fn block_on_case<Case: Future>(case: Case) -> Case::Output {
    tokio::task::block_in_place(|| Handle::current().block_on(case))
}

/// # Run Case On Runtime
///
/// Drives an async case to completion from a synchronous bolero property that
/// no runtime runs, on a runtime that all the cases of the process share.
pub(crate) fn run_case_on_runtime<Case: Future>(
    case: Case,
) -> io::Result<Case::Output> {
    SHARED_RUNTIME
        .as_ref()
        .map(|runtime| runtime.block_on(case))
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
}
