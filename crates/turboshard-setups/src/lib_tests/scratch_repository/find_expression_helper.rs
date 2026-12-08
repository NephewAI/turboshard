//! This module finds the expression helper for the tests.

use std::path::Path;

use crate::ExpressionHelper;

/// Finds the `node` on `PATH` and the helper script next to its `node_modules`.
pub(crate) fn find_expression_helper() -> ExpressionHelper {
    ExpressionHelper {
        node: "node".into(),
        script: Path::new(env!("TURBOSHARD_ACTION_DIR")).join("expressions.ts"),
    }
}
