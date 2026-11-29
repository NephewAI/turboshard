//! A running helper: its process and the two ends of its pipes.

use std::process::Stdio;

use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};

use super::Request;
use crate::actions::setups::expr::ExprError;
use crate::environment::{ExpressionHelper, Reason};

/// One reply line from the helper.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Reply<T> {
    /// What the request evaluated to.
    Ok(T),
    /// Why it didn't.
    Error(String),
}

/// A running helper: its process and the two ends of its pipes.
pub(super) struct Session {
    /// Killed when the session drops.
    _process: Child,
    /// Requests, a line each.
    requests: FramedWrite<ChildStdin, LinesCodec>,
    /// Replies, a line each.
    replies: FramedRead<ChildStdout, LinesCodec>,
}

impl Session {
    /// Starts the helper's Node process.
    pub(super) fn start(helper: &ExpressionHelper) -> Result<Self, ExprError> {
        let mut process = Command::new(&helper.node)
            .arg(&helper.script)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| Self::failure(&error))?;
        let stdin = process.stdin.take();
        let stdout = process.stdout.take();
        let (stdin, stdout) = stdin
            .zip(stdout)
            .ok_or_else(|| Self::failure("no pipes to the helper"))?;
        Ok(Self {
            _process: process,
            requests: FramedWrite::new(stdin, LinesCodec::new()),
            replies: FramedRead::new(stdout, LinesCodec::new()),
        })
    }

    /// A helper failure with this reason.
    pub(super) fn failure(reason: &(impl ToString + ?Sized)) -> ExprError {
        ExprError::Helper {
            reason: Reason::from(reason.to_string()),
        }
    }

    /// Writes a request line and reads the reply line.
    pub(super) async fn exchange<T: DeserializeOwned>(
        &mut self,
        request: &Request<'_>,
    ) -> Result<T, ExprError> {
        self.send(request).await?;
        self.receive().await
    }

    /// Writes a request as one line.
    async fn send(&mut self, request: &Request<'_>) -> Result<(), ExprError> {
        let line = serde_json::to_string(request)
            .map_err(|error| Self::failure(&error))?;
        self.requests
            .send(line)
            .await
            .map_err(|error| Self::failure(&error))
    }

    /// Reads one reply line.
    async fn receive<T: DeserializeOwned>(&mut self) -> Result<T, ExprError> {
        let line = self
            .replies
            .next()
            .await
            .ok_or_else(|| Self::failure("it exited"))?
            .map_err(|error| Self::failure(&error))?;
        serde_json::from_str::<Reply<T>>(&line)
            .map_err(|error| Self::failure(&error))?
            .into_result()
    }
}

impl<T> Reply<T> {
    /// The value, or the helper's reason for refusing.
    fn into_result(self) -> Result<T, ExprError> {
        match self {
            Self::Ok(value) => Ok(value),
            Self::Error(reason) => Err(ExprError::Rejected {
                reason: Reason::from(reason),
            }),
        }
    }
}
