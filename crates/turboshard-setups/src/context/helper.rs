//! Where a shard's expressions are evaluated.

use std::path::PathBuf;

use super::Contexts;

/// Where the expression helper and the Node that runs it are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionHelper {
    /// The `node` executable.
    pub node: PathBuf,
    /// The helper's script.
    pub script: PathBuf,
}

impl Contexts {
    /// Evaluates expressions with this helper.
    #[must_use]
    pub fn with_expressions(mut self, helper: ExpressionHelper) -> Self {
        self.expressions = Some(helper);
        self
    }
}
