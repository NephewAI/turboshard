//! GitHub's expression language: `${{ }}` scanning and evaluation over contexts.

mod call;
mod context;
mod error;
mod eval;
mod hash;
mod name;
mod piece;
mod status;
mod value;

pub use error::ExprError;
pub use name::ContextName;
pub use status::Status;

pub(crate) use context::ExprContext;
pub(crate) use piece::Piece;
pub(crate) use value::Value;

text_type!(
    /// Text that may hold `${{ }}` expressions, or a bare expression.
    ExprText
);

#[cfg(test)]
mod tests;
