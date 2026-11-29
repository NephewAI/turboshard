//! Step fields from the workflow models, as the text they were written in.

use github_actions_models::common::expr::LoE;
use github_actions_models::common::{Env, If, Uses};

/// Names with their texts.
pub(super) type Pairs<K> = Vec<(K, String)>;

/// Step fields read back as the text they were written in.
pub(super) struct Written;

impl Written {
    /// The `uses` text as written.
    pub(super) fn raw(uses: &Uses) -> String {
        match uses {
            Uses::Docker(image) => format!("docker://{}", image.raw()),
            other => other.raw().to_owned(),
        }
    }

    /// A literal-or-expression string as text.
    pub(super) fn text_of(value: &LoE<String>) -> String {
        match value {
            LoE::Expr(expr) => String::from(expr.as_curly()),
            LoE::Literal(text) => String::from(text.as_str()),
        }
    }

    /// A `continue-on-error` as text, none when it is a plain `false`.
    pub(super) fn tolerate_of(value: &LoE<bool>) -> Option<String> {
        match value {
            LoE::Expr(expr) => Some(String::from(expr.as_curly())),
            LoE::Literal(true) => Some(String::from("true")),
            LoE::Literal(false) => None,
        }
    }

    /// An `if` as text.
    pub(super) fn condition_of(condition: &If) -> String {
        match condition {
            If::Bool(flag) => flag.to_string(),
            If::Expr(text) => String::from(text.as_str()),
        }
    }

    /// A map of values, or why it isn't one.
    pub(super) fn pairs<K: From<String>>(
        map: &LoE<Env>,
    ) -> Result<Pairs<K>, String> {
        match map {
            LoE::Literal(env) => Ok(env
                .iter()
                .map(|(k, v)| (K::from(k.clone()), v.to_string()))
                .collect()),
            LoE::Expr(_) => {
                Err(String::from("`env` and `with` can't be one expression"))
            }
        }
    }
}
