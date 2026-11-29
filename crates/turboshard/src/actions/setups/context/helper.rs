//! Where a shard's expressions are evaluated.

use super::Contexts;
use crate::environment::ExpressionHelper;

impl Contexts {
    /// Evaluates expressions with this helper.
    #[must_use]
    pub fn with_expressions(mut self, helper: ExpressionHelper) -> Self {
        self.expressions = Some(helper);
        self
    }
}
