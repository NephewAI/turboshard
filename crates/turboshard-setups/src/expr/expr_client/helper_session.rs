//! A running helper: its process and the two ends of its pipes.

use std::process::Stdio;

use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};

use super::HelperRequest;
use crate::InvalidSetupError;
use crate::setup_contexts::ExpressionHelper;

/// One reply line from the helper.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum HelperReply<T> {
    /// What the request evaluated to.
    Ok(T),
    /// Why it didn't.
    Error(String),
}

/// A running helper: its process and the two ends of its pipes.
pub(super) struct HelperSession {
    /// Killed when the session drops.
    _process: Child,
    /// Requests, a line each.
    requests: FramedWrite<ChildStdin, LinesCodec>,
    /// Replies, a line each.
    replies: FramedRead<ChildStdout, LinesCodec>,
}

impl HelperSession {
    /// Starts the helper's Node process.
    pub(super) fn spawn_helper(
        helper: &ExpressionHelper,
    ) -> Result<Self, InvalidSetupError> {
        let mut process = Command::new(&helper.node)
            .arg(&helper.script)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| InvalidSetupError::from_helper_failure(&error))?;
        let stdin = process.stdin.take();
        let stdout = process.stdout.take();
        let no_pipes =
            InvalidSetupError::from_helper_failure("no pipes to the helper");
        let (stdin, stdout) = stdin.zip(stdout).ok_or(no_pipes)?;
        Ok(Self {
            _process: process,
            requests: FramedWrite::new(stdin, LinesCodec::new()),
            replies: FramedRead::new(stdout, LinesCodec::new()),
        })
    }

    /// Writes a request line and reads the reply line.
    pub(super) async fn exchange_request<T: DeserializeOwned>(
        &mut self,
        request: &HelperRequest<'_>,
    ) -> Result<T, InvalidSetupError> {
        self.send_request(request).await?;
        self.receive_reply().await
    }

    /// Writes a request as one line.
    async fn send_request(
        &mut self,
        request: &HelperRequest<'_>,
    ) -> Result<(), InvalidSetupError> {
        let line = serde_json::to_string(request)
            .map_err(|error| InvalidSetupError::from_helper_failure(&error))?;
        self.requests
            .send(line)
            .await
            .map_err(|error| InvalidSetupError::from_helper_failure(&error))
    }

    /// Reads one reply line.
    async fn receive_reply<T: DeserializeOwned>(
        &mut self,
    ) -> Result<T, InvalidSetupError> {
        let line = self
            .replies
            .next()
            .await
            .ok_or_else(|| InvalidSetupError::from_helper_failure("it exited"))?
            .map_err(|error| InvalidSetupError::from_helper_failure(&error))?;
        serde_json::from_str::<HelperReply<T>>(&line)
            .map_err(|error| InvalidSetupError::from_helper_failure(&error))?
            .into_result()
    }
}

impl<T> HelperReply<T> {
    /// The value, or the helper's reason for refusing.
    fn into_result(self) -> Result<T, InvalidSetupError> {
        match self {
            Self::Ok(value) => Ok(value),
            Self::Error(reason) => {
                Err(InvalidSetupError::ExprRejected { reason })
            }
        }
    }
}
