//! This module holds a running expression helper: its Node process and the two
//! ends of its pipes.

use std::process::Stdio;

use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};

use super::HelperRequest;
use crate::InvalidSetupError;
use crate::contexts::ExpressionHelper;

/// One reply line from the helper.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum HelperReply<T> {
    /// The value that the request evaluated to.
    Ok(T),
    /// The reason that the helper could not evaluate the request.
    Error(String),
}

/// A running helper, made of its process and the two ends of its pipes.
pub(super) struct HelperSession {
    /// The Node process, which is killed when the session drops.
    _process: Child,
    /// The writer of requests, one JSON line each.
    requests: FramedWrite<ChildStdin, LinesCodec>,
    /// The reader of replies, one JSON line each.
    replies: FramedRead<ChildStdout, LinesCodec>,
}

impl HelperSession {
    /// Starts the Node process of the helper and connects its pipes.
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

    /// Writes a request as one JSON line.
    async fn send_request(
        &mut self,
        request: &HelperRequest<'_>,
    ) -> Result<(), InvalidSetupError> {
        let line = serde_json::to_string(request)
            .map_err(|error| InvalidSetupError::from_helper_failure(&error))?;
        // Node's readline ends a line at U+2028 and U+2029 too.
        let line = line
            .replace('\u{2028}', "\\u2028")
            .replace('\u{2029}', "\\u2029");
        self.requests
            .send(line)
            .await
            .map_err(|error| InvalidSetupError::from_helper_failure(&error))
    }

    /// Reads one reply line and decodes it.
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
    /// Returns the value, or the reason that the helper gave for refusing.
    fn into_result(self) -> Result<T, InvalidSetupError> {
        match self {
            Self::Ok(value) => Ok(value),
            Self::Error(reason) => {
                Err(InvalidSetupError::ExprRejected { reason })
            }
        }
    }
}
