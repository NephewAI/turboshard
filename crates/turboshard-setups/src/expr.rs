//! This module holds the support for GitHub's expression language: scanning
//! `${{ }}` pieces out of text and evaluating them with Node.

mod client;
mod context;
mod context_name;
mod template;

use github_actions_models::common::If;

pub use context::ConditionStatus;
pub use context_name::ContextName;

pub(crate) use client::ExprClient;
pub(crate) use context::ExprContext;
pub(crate) use template::TemplatePiece;

/// Returns an `if` as expression text, writing a bool as `true` or `false`.
pub(crate) fn write_condition_text(condition: &If) -> String {
    match condition {
        If::Bool(flag) => flag.to_string(),
        If::Expr(text) => text.clone(),
    }
}

#[cfg(test)]
mod expr_tests;
