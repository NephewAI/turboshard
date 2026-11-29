//! What expressions read: the contexts and the job's status.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;

use super::client::{Mode, Request};
use super::{ConditionStatus, ExprClient, ExprError};

/// What expressions read: the contexts as JSON, and the job's status.
#[derive(Clone)]
pub(crate) struct ExprContext {
    /// The contexts, by name: `github`, `runner`, `env`, `matrix`, `steps`.
    pub(crate) contexts: Value,
    /// What `success()` and `failure()` judge.
    pub(crate) status: ConditionStatus,
    /// Where `hashFiles` looks.
    pub(crate) workspace: PathBuf,
    /// The shard's helper.
    pub(crate) client: Arc<ExprClient>,
}

impl ExprContext {
    /// Sends `text` to the helper in `mode`.
    pub(crate) async fn ask<T: serde::de::DeserializeOwned>(
        &self,
        mode: Mode,
        text: &str,
    ) -> Result<T, ExprError> {
        self.client
            .ask(&Request {
                text,
                mode,
                status: self.status,
                workspace: &self.workspace,
                contexts: &self.contexts,
            })
            .await
    }

    /// Text with every `${{ }}` replaced by its value.
    pub(crate) async fn interpolate(
        &self,
        text: &str,
    ) -> Result<String, ExprError> {
        self.ask(Mode::Interpolate, text).await
    }

    /// A step's `if`: bare or wrapped in `${{ }}`, true when it holds.
    pub(crate) async fn condition(
        &self,
        text: &str,
    ) -> Result<bool, ExprError> {
        self.ask(Mode::Condition, text).await
    }
}
