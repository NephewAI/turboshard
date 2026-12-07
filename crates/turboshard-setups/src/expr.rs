//! GitHub's expression language: `${{ }}` scanning, and evaluation by Node.

mod client;
mod condition_status;
mod context;
mod context_name;
mod template;

use github_actions_models::common::If;

pub use condition_status::ConditionStatus;
pub use context_name::ContextName;

pub(crate) use client::ExprClient;
pub(crate) use context::ExprContext;
pub(crate) use template::TemplatePiece;

/// An `if` as its expression text; a bool becomes `true` or `false`.
pub(crate) fn write_condition_text(condition: &If) -> String {
    match condition {
        If::Bool(flag) => flag.to_string(),
        If::Expr(text) => text.clone(),
    }
}

#[cfg(test)]
mod tests;
