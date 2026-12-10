//! This module turns step fields from the workflow models back into the text in
//! which they were written.

use github_actions_models::common::expr::LoE;
use github_actions_models::common::{Env, If};
use turboshard_config::StepId;

use super::{StepMode, StepSpec, StepWork};
use crate::InvalidSetupError;
use crate::expr::write_condition_text;

/// The fields that a step of the config and a step of a composite action both
/// have, borrowed from the workflow models.
pub(super) struct StepFields<'a> {
    /// The `id` of the step.
    pub(super) id: Option<&'a str>,
    /// The `name` of the step.
    pub(super) name: Option<&'a str>,
    /// The `if` condition of the step.
    pub(super) condition: Option<&'a If>,
    /// The `env` of the step.
    pub(super) env: &'a LoE<Env>,
    /// The `continue-on-error` value of the step.
    pub(super) tolerate: &'a LoE<bool>,
    /// Whether the step runs in the background.
    pub(super) mode: StepMode,
}

impl StepFields<'_> {
    /// Builds the step spec of these fields around the work that the step does.
    pub(super) fn into_spec(
        self,
        work: StepWork,
    ) -> Result<StepSpec, InvalidSetupError> {
        Ok(StepSpec {
            id: self.id.map(StepId::from),
            name: self.name.map(String::from),
            condition: self.condition.map(write_condition_text),
            env: write_keyed_texts(self.env)?,
            tolerate: write_tolerate_text(self.tolerate),
            mode: self.mode,
            work,
        })
    }
}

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
