//! Runs an async case inside a bolero property.

use std::future::Future;

/// Drives `case` to completion from a property's sync closure.
pub(crate) fn block_on_future<Case: Future>(case: Case) -> Case::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(case)
    })
}
