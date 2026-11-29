use std::future::Future;

/// Runs async cases from a bolero property on a multi-thread test.
pub(crate) struct BlockOn;

impl BlockOn {
    /// Drives `case` to completion from the property's sync closure.
    pub(crate) fn run_case<Case: Future>(case: Case) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}
