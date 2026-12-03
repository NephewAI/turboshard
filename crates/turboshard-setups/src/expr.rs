//! GitHub's expression language: `${{ }}` scanning, and evaluation by Node.

mod condition_status;
mod context_name;
mod expr_client;
mod expr_context;
mod expr_error;
mod template_piece;

use github_actions_models::common::If;

pub use condition_status::ConditionStatus;
pub use context_name::ContextName;
pub use expr_error::ExprError;

pub(crate) use expr_client::ExprClient;
pub(crate) use expr_context::ExprContext;
pub(crate) use template_piece::TemplatePiece;

/// An `if` as its expression text; a bool becomes `true` or `false`.
pub(crate) fn write_condition_text(condition: &If) -> String {
    match condition {
        If::Bool(flag) => flag.to_string(),
        If::Expr(text) => text.clone(),
    }
}

#[cfg(test)]
mod tests;
