//! Where a shard's expressions are evaluated.

use std::path::PathBuf;

/// Where the expression helper and the Node that runs it are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionHelper {
    /// The `node` executable.
    pub node: PathBuf,
    /// The helper's script.
    pub script: PathBuf,
}
