//! This module holds the client of the Node helper that evaluates expressions,
//! with one helper per shard.

use std::path::Path;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{Mutex, OnceCell};

mod helper;

use helper::HelperSession;

use super::ConditionStatus;
use crate::InvalidSetupError;
use crate::contexts::ExpressionHelper;

/// How the helper reads the text of a request.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum HelperMode {
    /// The text is a step's `if`, which the helper evaluates to a bool.
    Condition,
    /// The text is a template in which the helper replaces every `${{ }}`.
    Interpolate,
}

/// One request line that is sent to the helper.
#[derive(Debug, Serialize)]
pub(crate) struct HelperRequest<'a> {
    /// The expression or the template text.
    pub(super) text: &'a str,
    /// How the helper reads the text.
    pub(super) mode: HelperMode,
    /// The job status that `success()` and similar functions judge.
    pub(super) status: ConditionStatus,
    /// The directory where `hashFiles` looks.
    pub(super) workspace: &'a Path,
    /// The contexts that the expression can read, by name.
    pub(super) contexts: &'a Value,
}

/// The helper of a shard, which the first request starts.
pub(crate) struct ExprClient {
    /// The locations of Node and of the script, or `None` when the launcher did
    /// not set them.
    helper: Option<ExpressionHelper>,
    /// The running helper session, once it has started.
    session: OnceCell<Mutex<HelperSession>>,
}

impl ExprClient {
    /// Creates a client that starts `helper` when it is first asked.
    pub(crate) const fn new(helper: Option<ExpressionHelper>) -> Self {
        Self {
            helper,
            session: OnceCell::const_new(),
        }
    }

    /// Sends a request to the helper and reads its reply.
    pub(super) async fn ask_session<T: DeserializeOwned>(
        &self,
        request: &HelperRequest<'_>,
    ) -> Result<T, InvalidSetupError> {
        let session = self
            .session
            .get_or_try_init(|| async { self.start_session() })
            .await?;
        session.lock().await.exchange_request(request).await
    }

    /// Starts the Node process of the helper.
    fn start_session(&self) -> Result<Mutex<HelperSession>, InvalidSetupError> {
        let helper = self.helper.as_ref().ok_or_else(|| {
            InvalidSetupError::from_helper_failure(
                "TURBOSHARD_NODE and TURBOSHARD_ACTION_DIR unset",
            )
        })?;
        HelperSession::spawn_helper(helper).map(Mutex::new)
    }
}
