use std::future::Future;

/// Drives async `case` to completion from a bolero property's sync closure.
pub(crate) fn block_on_case<Case: Future>(case: Case) -> Case::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(case)
    })
}
