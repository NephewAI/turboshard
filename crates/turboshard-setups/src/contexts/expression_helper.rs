//! This module holds the location of the helper that evaluates expressions.

use std::path::PathBuf;

/// # Expression Helper Location
///
/// The paths of the Node executable and of the helper script that it runs to
/// evaluate expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionHelper {
    /// The path of the `node` executable.
    pub node: PathBuf,
    /// The path of the helper's script.
    pub script: PathBuf,
}
