//! Runs an async case inside a bolero property.

use std::future::Future;

/// Runs an async case inside a bolero property on a multi-thread test.
pub(in super::super) struct Block;

impl Block {
    /// Drives `case` to completion from the property's sync closure.
    pub(in super::super) fn on<Case: Future>(case: Case) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}
