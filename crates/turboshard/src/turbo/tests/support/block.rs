use std::future::Future;

/// Runs async cases from a bolero property on a multi-thread test.
pub(in crate::turbo) struct Block;

impl Block {
    /// Drives `case` to completion from the property's sync closure.
    pub(in crate::turbo) fn on<Case: Future>(case: Case) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}
