//! Step fields from the workflow models, as the text they were written in.

use github_actions_models::common::expr::LoE;
use github_actions_models::common::{Env, If, Uses};

use super::super::expr::ExprText;
use crate::environment::Reason;

/// Names with their texts, and why a map written as one expression isn't read.
pub(super) type Pairs<K> = (Vec<(K, ExprText)>, Vec<Reason>);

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
    pub(super) fn text_of(value: &LoE<String>) -> ExprText {
        match value {
            LoE::Expr(expr) => ExprText::from(expr.as_curly()),
            LoE::Literal(text) => ExprText::from(text.as_str()),
        }
    }

    /// A `continue-on-error` as text, none when it is a plain `false`.
    pub(super) fn tolerate_of(value: &LoE<bool>) -> Option<ExprText> {
        match value {
            LoE::Expr(expr) => Some(ExprText::from(expr.as_curly())),
            LoE::Literal(true) => Some(ExprText::from("true")),
            LoE::Literal(false) => None,
        }
    }

    /// An `if` as text.
    pub(super) fn condition_of(condition: &If) -> ExprText {
        match condition {
            If::Bool(flag) => ExprText::from(flag.to_string()),
            If::Expr(text) => ExprText::from(text.as_str()),
        }
    }

    /// A map of values, or why it isn't one.
    pub(super) fn pairs<K: From<String>>(map: &LoE<Env>) -> Pairs<K> {
        match map {
            LoE::Literal(env) => (
                env.iter()
                    .map(|(k, v)| {
                        (K::from(k.clone()), ExprText::from(v.to_string()))
                    })
                    .collect(),
                Vec::new(),
            ),
            LoE::Expr(_) => (
                Vec::new(),
                vec![Reason::from("`env` and `with` can't be one expression")],
            ),
        }
    }
}
