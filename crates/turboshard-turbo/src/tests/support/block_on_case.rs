//! Runs an async test case from the synchronous closure of a bolero property.

use std::future::Future;

/// Drives the async `case` to completion from the synchronous closure of a
/// bolero property.
pub(crate) fn block_on_case<Case: Future>(case: Case) -> Case::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(case)
    })
}
