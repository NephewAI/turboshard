//! The docs' examples (docs.github.com expressions page) and their contexts.

use std::path::PathBuf;

use serde::Deserialize;

use crate::actions::setups::expr::{ExprContext, Status, Value};

/// One documented example.
#[derive(Debug, Deserialize)]
pub(in crate::actions::setups::expr) struct Case {
    /// The expression.
    pub(in crate::actions::setups::expr) expr: String,
    /// What the docs say it gives.
    result: serde_json::Value,
    /// What `success()` and friends judge.
    #[serde(default)]
    status: CaseStatus,
    /// How the expression is read.
    #[serde(default)]
    mode: Mode,
}

/// The status a case runs under.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum CaseStatus {
    /// The job has not failed.
    #[default]
    Success,
    /// A step failed.
    Failure,
    /// The run was cancelled.
    Cancelled,
}

/// How a case reads its expression.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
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
pub(in crate::actions::setups::expr) struct DocsFile {
    /// The contexts, by name.
    contexts: serde_json::Value,
    /// The examples.
    pub(in crate::actions::setups::expr) cases: Vec<Case>,
}

impl Case {
    /// The documented value.
    pub(in crate::actions::setups::expr) fn expected(&self) -> Value {
        Value::from_json(&self.result)
    }
}

impl DocsFile {
    /// The docs' examples and contexts.
    pub(in crate::actions::setups::expr) fn load() -> Self {
        serde_json::from_str(include_str!("../fixtures/docs.json"))
            .unwrap_or_else(|_| Self::empty())
    }

    /// No contexts and no examples.
    pub(in crate::actions::setups::expr) fn empty() -> Self {
        Self {
            contexts: serde_json::Value::Null,
            cases: Vec::new(),
        }
    }

    /// An evaluation context over the contexts, hashing files in `workspace`.
    pub(in crate::actions::setups::expr) fn context(
        &self,
        workspace: PathBuf,
    ) -> ExprContext {
        let part = |name: &str| {
            self.contexts
                .get(name)
                .map_or(Value::Null, Value::from_json)
        };
        ExprContext {
            github: part("github"),
            runner: Value::Null,
            env: part("env"),
            matrix: part("matrix"),
            steps: Value::Null,
            inputs: None,
            status: Status::Success,
            workspace,
        }
    }
}

impl Case {
    /// The value this case gives under `context`, in its own mode and status.
    pub(in crate::actions::setups::expr) fn actual(
        &self,
        context: &ExprContext,
    ) -> Value {
        let status = match self.status {
            CaseStatus::Success => Status::Success,
            CaseStatus::Failure => Status::Failure,
            CaseStatus::Cancelled => Status::Cancelled,
        };
        let context = ExprContext {
            status,
            ..context.clone()
        };
        match self.mode {
            Mode::Evaluate => context.evaluate(&self.expr).unwrap_or_default(),
            Mode::Fails => Value::Bool(context.evaluate(&self.expr).is_err()),
            Mode::Condition => {
                Value::Bool(context.condition(&self.expr).unwrap_or(false))
            }
            Mode::Interpolate => {
                Value::Text(context.interpolate(&self.expr).unwrap_or_default())
            }
        }
    }
}
