//! What a shard's setups read from the run: contexts and output targets.

mod env;
mod error;
mod helper;
mod matrix;
mod run;
mod runner;
mod runner_value;
mod secret;
mod sink;
mod values;

use crate::fetch::ZipballSource;
use serde_json::Value;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use env::BaseEnv;
pub use error::ContextError;
pub use helper::ExpressionHelper;
pub use matrix::MatrixContext;
pub use run::{RunContext, RunNumber};
pub use runner::{
    RunnerArch, RunnerContext, RunnerDebug, RunnerOs, RunnerValueError,
};
pub use secret::SecretValue;
pub use sink::LogSink;

pub(super) use env::ProcessEnv;

/// Everything `SetupContexts` reads from the run.
#[derive(Clone)]
pub struct SetupContexts {
    /// The run's `GITHUB_*` values.
    pub(super) run: RunContext,
    /// The runner's `RUNNER_*` values.
    pub(super) runner: RunnerContext,
    /// The environment steps start from.
    pub(super) env: BaseEnv,
    /// The matrix entry.
    pub(super) matrix: Value,
    /// The event payload.
    pub(super) event: Value,
    /// The real step summary.
    pub(super) summary: Option<PathBuf>,
    /// For downloading remote actions.
    pub(super) zipballs: Option<Arc<dyn ZipballSource>>,
    /// Where logs go.
    pub(super) sink: LogSink,
    /// The run step's `github-token`, which `github.token` reads.
    pub(super) token: Option<SecretValue>,
    /// Where steps run.
    pub(super) workspace: PathBuf,
    /// Where steps keep their files.
    pub(super) temp: PathBuf,
    /// The Node helper that evaluates expressions.
    pub(super) expressions: Option<ExpressionHelper>,
}

impl fmt::Debug for SetupContexts {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SetupContexts")
            .field("workspace", &self.workspace)
            .finish_non_exhaustive()
    }
}

impl SetupContexts {
    /// The contexts for a shard from the run step's env; reads the event file.
    pub fn new(
        run: RunContext,
        runner: RunnerContext,
        env: BaseEnv,
        matrix: &MatrixContext,
        (workspace, temp): (PathBuf, PathBuf),
    ) -> Result<Self, ContextError> {
        let event = Self::read_event(run.event_path.as_deref())?;
        Ok(Self {
            run,
            runner,
            env,
            matrix: matrix.0.clone(),
            event,
            summary: None,
            zipballs: None,
            token: None,
            sink: LogSink::to_stdout(),
            workspace,
            temp,
            expressions: None,
        })
    }

    /// The event payload, `null` when the run has none.
    fn read_event(path: Option<&Path>) -> Result<Value, ContextError> {
        let Some(path) = path.filter(|path| path.is_file()) else {
            return Ok(Value::Null);
        };
        let wrong = |reason: String| ContextError::Event { reason };
        let text =
            std::fs::read_to_string(path).map_err(|e| wrong(e.to_string()))?;
        let json =
            serde_json::from_str(&text).map_err(|e| wrong(e.to_string()))?;
        Ok(json)
    }

    /// Makes `github.token` this token, which the log never shows.
    #[must_use]
    pub fn with_token(mut self, token: SecretValue) -> Self {
        self.token = Some(token);
        self
    }

    /// Downloads remote actions from this source.
    #[must_use]
    pub fn with_zipballs(mut self, zipballs: Arc<dyn ZipballSource>) -> Self {
        self.zipballs = Some(zipballs);
        self
    }

    /// Appends each step's `GITHUB_STEP_SUMMARY` to this file.
    #[must_use]
    pub fn with_summary(mut self, summary: PathBuf) -> Self {
        self.summary = Some(summary);
        self
    }

    /// Prints logs to this sink.
    #[must_use]
    pub fn with_sink(mut self, sink: LogSink) -> Self {
        self.sink = sink;
        self
    }
}
