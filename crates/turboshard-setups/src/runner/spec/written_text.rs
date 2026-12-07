//! This module turns step fields from the workflow models back into the text in
//! which they were written.

use github_actions_models::common::Env;
use github_actions_models::common::expr::LoE;

use crate::InvalidSetupError;

/// Names paired with their texts.
pub(super) type KeyedPairs<K> = Vec<(K, String)>;

/// Writes a literal-or-expression string as text.
pub(super) fn write_string_text(value: &LoE<String>) -> String {
    match value {
        LoE::Expr(expr) => String::from(expr.as_curly()),
        LoE::Literal(text) => String::from(text.as_str()),
    }
}

/// Writes a `continue-on-error` value as text, or `None` when it is a plain
/// `false`.
pub(super) fn write_tolerate_text(value: &LoE<bool>) -> Option<String> {
    match value {
        LoE::Expr(expr) => Some(String::from(expr.as_curly())),
        LoE::Literal(true) => Some(String::from("true")),
        LoE::Literal(false) => None,
    }
}

/// Writes a map of values as keyed texts, or reports that the map is a single
/// expression.
pub(super) fn write_keyed_texts<K: From<String>>(
    map: &LoE<Env>,
) -> Result<KeyedPairs<K>, InvalidSetupError> {
    match map {
        LoE::Literal(env) => Ok(env
            .iter()
            .map(|(k, v)| (K::from(k.clone()), v.to_string()))
            .collect()),
        LoE::Expr(_) => Err(InvalidSetupError::Unsupported {
            reason: String::from("`env` and `with` can't be one expression"),
        }),
    }
}
