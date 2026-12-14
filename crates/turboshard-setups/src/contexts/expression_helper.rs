//! This module holds the location of the helper that evaluates expressions.

use std::path::{Path, PathBuf};

/// # Expression Helper Location
///
/// The paths of the Node executable and of the helper script that it runs to
/// evaluate expressions. The same Node runs JavaScript actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionHelper {
    /// The path of the `node` executable, which also runs JavaScript actions.
    pub node: PathBuf,
    /// The path of the helper's script.
    pub script: PathBuf,
}

impl ExpressionHelper {
    /// Builds the command line that runs `script` on this Node.
    pub(crate) fn build_node_argv(&self, script: &Path) -> Vec<String> {
        [self.node.as_path(), script]
            .map(|path| path.display().to_string())
            .to_vec()
    }
}
