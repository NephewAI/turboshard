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
    /// The helper refused an expression.
    #[error("{reason}")]
    Rejected {
        /// What the helper said.
        reason: Reason,
    },
    /// The helper couldn't be started or has stopped answering.
    #[error("the expression helper failed: {reason}")]
    Helper {
        /// What went wrong.
        reason: Reason,
    },
}
