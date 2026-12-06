//! Where the expression helper and the Node that runs it are.

use turboshard_setups::ExpressionHelper;

use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;

impl CapturedVars {
    /// The helper the launcher names, or none when it names neither.
    pub(super) fn expression_helper(&self) -> Option<ExpressionHelper> {
        let node = self.read_path(KnownVar::NODE)?;
        let directory = self.read_path(KnownVar::ACTION_DIR)?;
        Some(ExpressionHelper {
            node,
            script: directory.join("expressions.ts"),
        })
    }
}
