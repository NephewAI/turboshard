//! The helpers that the tests of this module share.

pub(crate) mod archives;
mod repository;

pub(crate) use repository::*;
use std::future::Future;
use std::path::Path;

use crate::ExpressionHelper;

/// Drives `case` to completion from the synchronous closure of a property.
pub(crate) fn block_on_future<Case: Future>(case: Case) -> Case::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(case)
    })
}

/// Finds the `node` on `PATH` and the helper script next to its `node_modules`.
pub(crate) fn find_expression_helper() -> ExpressionHelper {
    let path = option_env!("PATH").unwrap_or_default();
    let node = std::env::split_paths(path)
        .map(|dir| dir.join("node"))
        .find(|candidate| candidate.is_file())
        .unwrap();
    ExpressionHelper {
        node,
        script: Path::new(env!("TURBOSHARD_ACTION_DIR")).join("expressions.ts"),
    }
}
