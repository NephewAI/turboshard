//! What can go wrong in an expression.

/// Something wrong in an expression.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExprError {
    /// The expression doesn't parse.
    #[error("`{text}` isn't a valid expression: {reason}")]
    Parse {
        /// The expression.
        text: String,
        /// What the parser said.
        reason: String,
    },
    /// A `${{` with no closing `}}`.
    #[error("`${{{{` in `{text}` is never closed with `}}}}`")]
    Unclosed {
        /// The text it opened in.
        text: String,
    },
    /// The helper refused an expression.
    #[error("{reason}")]
    Rejected {
        /// What the helper said.
        reason: String,
    },
    /// The helper couldn't be started or has stopped answering.
    #[error("the expression helper failed: {reason}")]
    Helper {
        /// What went wrong.
        reason: String,
    },
}

impl ExprError {
    /// A helper failure with this reason.
    pub(super) fn from_helper_failure(
        reason: &(impl ToString + ?Sized),
    ) -> Self {
        Self::Helper {
            reason: reason.to_string(),
        }
    }
}
