//! The docs' examples and the contexts they read.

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
