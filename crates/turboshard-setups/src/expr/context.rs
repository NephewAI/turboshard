//! What expressions read: the contexts and the job's status.

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ExprClient;
use super::client::{HelperMode, HelperRequest};
use crate::InvalidSetupError;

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
    pub(crate) async fn ask_helper<T: serde::de::DeserializeOwned>(
        &self,
        mode: HelperMode,
        text: &str,
    ) -> Result<T, InvalidSetupError> {
        self.client
            .ask_session(&HelperRequest {
                text,
                mode,
                status: self.status,
                workspace: &self.workspace,
                contexts: &self.contexts,
            })
            .await
    }

    /// Text with every `${{ }}` replaced by its value.
    pub(crate) async fn interpolate_text(
        &self,
        text: &str,
    ) -> Result<String, InvalidSetupError> {
        self.ask_helper(HelperMode::Interpolate, text).await
    }

    /// A step's `if`: bare or wrapped in `${{ }}`, true when it holds.
    pub(crate) async fn evaluate_condition(
        &self,
        text: &str,
    ) -> Result<bool, InvalidSetupError> {
        self.ask_helper(HelperMode::Condition, text).await
    }
}

/// How the shard or the steps so far are doing, for `success()` and friends.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum ConditionStatus {
    /// Nothing has failed.
    Success,
    /// Something failed.
    Failure,
    /// The run was cancelled.
    Cancelled,
}
