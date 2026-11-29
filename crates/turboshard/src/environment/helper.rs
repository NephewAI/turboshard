//! Where the expression helper and the Node that runs it are.

use std::path::PathBuf;

use super::var::Var;
use super::vars::Vars;

/// The Node to run and the helper script it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionHelper {
    /// The `node` executable.
    pub node: PathBuf,
    /// `expressions.mjs`, beside its `node_modules`.
    pub script: PathBuf,
}

impl ExpressionHelper {
    /// The helper the launcher names, or none when it names neither.
    pub(super) fn from_vars(vars: &Vars) -> Option<Self> {
        let node = vars.path(Var::NODE)?;
        let directory = vars.path(Var::ACTION_DIR)?;
        Some(Self {
            node,
            script: directory.join("expressions.mjs"),
        })
    }
}
