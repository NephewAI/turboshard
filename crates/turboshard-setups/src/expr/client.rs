//! The Node helper that evaluates expressions, one per shard.

use std::path::Path;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{Mutex, OnceCell};

mod session;

use session::HelperSession;

use super::{ConditionStatus, ExprError};
use crate::context::ExpressionHelper;

/// How the helper reads a request's text.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum HelperMode {
    /// An expression's value.
    Evaluate,
    /// A step's `if`, as a bool.
    Condition,
    /// Text with every `${{ }}` replaced.
    Interpolate,
}

/// One request line to the helper.
#[derive(Debug, Serialize)]
pub(crate) struct HelperRequest<'a> {
    /// The expression or text.
    pub(super) text: &'a str,
    /// How to read it.
    pub(super) mode: HelperMode,
    /// What `success()` and friends judge.
    pub(super) status: ConditionStatus,
    /// Where `hashFiles` looks.
    pub(super) workspace: &'a Path,
    /// The contexts, by name.
    pub(super) contexts: &'a Value,
}

/// The helper of a shard, started by its first request.
pub(crate) struct ExprClient {
    /// Where to find Node and the script, when the launcher said.
    helper: Option<ExpressionHelper>,
    /// The session, once started.
    session: OnceCell<Mutex<HelperSession>>,
}

impl ExprClient {
    /// A client that starts `helper` when first asked.
    pub(crate) const fn new(helper: Option<ExpressionHelper>) -> Self {
        Self {
            helper,
            session: OnceCell::const_new(),
        }
    }

    /// Sends a request and reads its reply.
    pub(super) async fn ask_session<T: DeserializeOwned>(
        &self,
        request: &HelperRequest<'_>,
    ) -> Result<T, ExprError> {
        let session = self
            .session
            .get_or_try_init(|| async { self.start_session() })
            .await?;
        session.lock().await.exchange_request(request).await
    }

    /// Starts the helper's Node process.
    fn start_session(&self) -> Result<Mutex<HelperSession>, ExprError> {
        let helper = self.helper.as_ref().ok_or_else(|| {
            HelperSession::build_failure(
                "TURBOSHARD_NODE and TURBOSHARD_ACTION_DIR unset",
            )
        })?;
        HelperSession::spawn_helper(helper).map(Mutex::new)
    }
}
