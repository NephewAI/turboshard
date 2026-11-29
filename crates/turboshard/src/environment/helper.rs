//! Where the expression helper and the Node that runs it are.

use turboshard_setups::ExpressionHelper;

use super::var::Var;
use super::vars::Vars;

impl Vars {
    /// The helper the launcher names, or none when it names neither.
    pub(super) fn expression_helper(&self) -> Option<ExpressionHelper> {
        let node = self.path(Var::NODE)?;
        let directory = self.path(Var::ACTION_DIR)?;
        Some(ExpressionHelper {
            node,
            script: directory.join("expressions.mjs"),
        })
    }
}
