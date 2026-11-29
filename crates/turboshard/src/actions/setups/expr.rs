//! GitHub's expression language: `${{ }}` scanning, and evaluation by Node.

mod client;
mod context;
mod error;
mod json;
mod name;
mod piece;
mod status;

pub use error::ExprError;
pub use name::ContextName;
pub use status::Status;

pub(crate) use client::ExprClient;
pub(crate) use context::ExprContext;
pub(crate) use json::{build_object, show_or_null, show_text};
pub(crate) use piece::Piece;

text_type!(
    /// Text that may hold `${{ }}` expressions, or a bare expression.
    ExprText
);

#[cfg(test)]
mod tests;
