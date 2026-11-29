//! GitHub's expression language: `${{ }}` scanning, and evaluation by Node.

mod client;
mod context;
mod error;
mod json;
mod name;
mod piece;
mod status;

use github_actions_models::common::If;

pub use error::ExprError;
pub use name::ContextName;
pub use status::ConditionStatus;

pub(crate) use client::ExprClient;
pub(crate) use context::ExprContext;
pub(crate) use json::{build_object, show_or_null, show_text};
pub(crate) use piece::TemplatePiece;

/// An `if` as its expression text; a bool becomes `true` or `false`.
pub(crate) fn condition_text(condition: &If) -> String {
    match condition {
        If::Bool(flag) => flag.to_string(),
        If::Expr(text) => text.clone(),
    }
}

#[cfg(test)]
mod tests;
