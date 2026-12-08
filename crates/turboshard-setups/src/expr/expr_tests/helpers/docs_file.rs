//! This module holds the examples from the GitHub docs expressions page, with
//! the contexts that they read.

use serde::Deserialize;
use serde_json::Value;

use crate::InvalidSetupError;
use crate::expr::client::HelperMode;
use crate::expr::{ConditionStatus, ExprContext};

/// One example from the docs.
#[derive(Debug, Deserialize)]
pub(crate) struct DocsCase {
    /// The expression to evaluate.
    pub(crate) expr: String,
    /// The result that the docs give for the expression.
    pub(crate) result: Value,
    /// The job status that `success()` and similar functions judge, which
    /// defaults to success.
    #[serde(default = "DocsCase::assume_success")]
    pub(crate) status: ConditionStatus,
    /// How the expression is read.
    #[serde(default)]
    pub(crate) mode: CaseMode,
    /// A note on where the library's answer differs from the GitHub runner's,
    /// if it does.
    pub(crate) note: Option<String>,
}

/// How a case reads its expression.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CaseMode {
    /// The expression is evaluated, and an error gives null.
    #[default]
    Evaluate,
    /// The case checks whether evaluating the expression is an error.
    Fails,
    /// The expression is a step's `if`, which evaluates to a bool.
    Condition,
    /// The text is a template in which every `${{ }}` is replaced.
    Interpolate,
}

/// The examples of the docs with the contexts that they read.
#[derive(Debug, Deserialize)]
pub(crate) struct DocsFile {
    /// The contexts, by name.
    pub(crate) contexts: Value,
    /// The examples.
    pub(crate) cases: Vec<DocsCase>,
}

impl DocsCase {
    /// Returns the status of a case that does not name one.
    const fn assume_success() -> ConditionStatus {
        ConditionStatus::Success
    }
}

impl DocsFile {
    /// Reads the examples and contexts that are bundled with the tests.
    pub(crate) fn read_bundled_docs() -> serde_json::Result<Self> {
        serde_json::from_str(include_str!("../../fixtures/docs.json"))
    }
}

impl DocsCase {
    /// Evaluates the case under `base` and returns its value, or `None` when it
    /// errors.
    pub(crate) async fn answer_under(
        &self,
        base: &ExprContext,
    ) -> Option<Value> {
        let cx = ExprContext {
            status: self.status,
            ..base.clone()
        };
        let text = &self.expr;
        match self.mode {
            CaseMode::Evaluate => cx.evaluate_value(text).await.ok(),
            CaseMode::Fails => cx
                .evaluate_value::<Value>(text)
                .await
                .err()
                .filter(|error| {
                    matches!(error, InvalidSetupError::ExprRejected { .. })
                })
                .map(|_| Value::Bool(true)),
            CaseMode::Condition => cx
                .ask_helper(HelperMode::Condition, text)
                .await
                .ok()
                .map(Value::Bool),
            CaseMode::Interpolate => cx
                .ask_helper(HelperMode::Interpolate, text)
                .await
                .ok()
                .map(Value::String),
        }
    }
}
