//! This module holds what expressions read: the contexts and the status of the
//! job.

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ExprClient;
use super::client::{HelperMode, HelperRequest};
use crate::InvalidSetupError;

/// Everything that an expression reads, which is the contexts as JSON and the
/// status of the job.
#[derive(Clone)]
pub(crate) struct ExprContext {
    /// The contexts by name, such as `github`, `runner`, `env`, `matrix` and
    /// `steps`.
    pub(crate) contexts: Value,
    /// The status that `success()` and `failure()` judge.
    pub(crate) status: ConditionStatus,
    /// The directory where `hashFiles` looks.
    pub(crate) workspace: PathBuf,
    /// The helper client of the shard.
    pub(crate) client: Arc<ExprClient>,
}

impl ExprContext {
    /// Sends `text` to the helper in the given mode and decodes the reply.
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

    /// Returns the text with every `${{ }}` replaced by its value.
    pub(crate) async fn interpolate_text(
        &self,
        text: &str,
    ) -> Result<String, InvalidSetupError> {
        self.ask_helper(HelperMode::Interpolate, text).await
    }

    /// Evaluates a step's `if`, written bare or wrapped in `${{ }}`, to true
    /// when it holds.
    pub(crate) async fn evaluate_condition(
        &self,
        text: &str,
    ) -> Result<bool, InvalidSetupError> {
        self.ask_helper(HelperMode::Condition, text).await
    }
}

/// # Condition Status
///
/// How the shard or its steps so far are doing, which `success()` and similar
/// functions judge.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum ConditionStatus {
    /// Nothing has failed.
    Success,
    /// Something has failed.
    Failure,
    /// The run was cancelled.
    Cancelled,
}
