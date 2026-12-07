//! The docs' examples (docs.github.com expressions page) and their contexts.

use serde::Deserialize;
use serde_json::Value;

use crate::InvalidSetupError;
use crate::expr::expr_client::HelperMode;
use crate::expr::{ConditionStatus, ExprContext};

/// One documented example.
#[derive(Debug, Deserialize)]
pub(super) struct DocsCase {
    /// The expression.
    pub(super) expr: String,
    /// What the docs say it gives.
    pub(super) result: Value,
    /// What `success()` and friends judge.
    #[serde(default = "DocsCase::assume_success")]
    pub(super) status: ConditionStatus,
    /// How the expression is read.
    #[serde(default)]
    pub(super) mode: CaseMode,
    /// Where the library's answer differs from GitHub's runner.
    pub(super) note: Option<String>,
}

/// How a case reads its expression.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum CaseMode {
    /// Evaluated; an error gives null.
    #[default]
    Evaluate,
    /// Whether evaluating is an error.
    Fails,
    /// A step's `if`, as a bool.
    Condition,
    /// Text with `${{ }}` replaced.
    Interpolate,
}

/// The docs' examples with the contexts they read.
#[derive(Debug, Deserialize)]
pub(super) struct DocsFile {
    /// The contexts, by name.
    pub(super) contexts: Value,
    /// The examples.
    pub(super) cases: Vec<DocsCase>,
}

impl DocsCase {
    /// The status of a case that doesn't name one.
    const fn assume_success() -> ConditionStatus {
        ConditionStatus::Success
    }
}

impl DocsFile {
    /// The docs' examples and contexts.
    pub(super) fn read_bundled_docs() -> serde_json::Result<Self> {
        serde_json::from_str(include_str!("../fixtures/docs.json"))
    }
}

impl DocsCase {
    /// What the case gives under `base`, or none when it errors.
    pub(super) async fn answer_under(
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
