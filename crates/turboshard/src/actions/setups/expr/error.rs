//! What can go wrong in an expression.

use super::ExprText;
use crate::environment::Reason;

/// Something wrong in an expression.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExprError {
    /// The expression doesn't parse.
    #[error("`{text}` isn't a valid expression: {reason}")]
    Parse {
        /// The expression.
        text: ExprText,
        /// What the parser said.
        reason: Reason,
    },
    /// A `${{` with no closing `}}`.
    #[error("`${{{{` in `{text}` is never closed with `}}}}`")]
    Unclosed {
        /// The text it opened in.
        text: ExprText,
    },
    /// A context the run doesn't supply.
    #[error("the `{name}` context isn't available to a setup")]
    Unavailable {
        /// The context as written.
        name: Reason,
    },
    /// A function was given something it can't use.
    #[error("{function}: {reason}")]
    Function {
        /// The function.
        function: Reason,
        /// What was wrong.
        reason: Reason,
    },
}
