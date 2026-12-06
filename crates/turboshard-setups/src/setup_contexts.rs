//! What a shard's setups read from the run: contexts and output targets.

mod base_env;
mod context_error;
mod context_values;
mod expression_helper;
mod log_sink;
mod run_context;
mod runner_context;

use crate::fetch::ZipballSource;
use secrecy::SecretString;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::{fmt, io};

pub use base_env::BaseEnv;
pub use context_error::ContextError;
pub use expression_helper::ExpressionHelper;
pub use log_sink::LogSink;
pub use run_context::{RunContext, RunNumber};
pub use runner_context::{
    RunnerArch, RunnerContext, RunnerDebug, RunnerOs, RunnerValueError,
};

pub(super) use base_env::ProcessEnv;

/// What a shard's setups read from the run, and where their output goes.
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
    pub(super) token: Option<SecretString>,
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
        matrix: &impl Serialize,
        (workspace, temp): (PathBuf, PathBuf),
    ) -> Result<Self, ContextError> {
        let event = run.read_event()?;
        Ok(Self {
            run,
            runner,
            env,
            matrix: serde_json::to_value(matrix).map_err(|error| {
                ContextError::Matrix {
                    reason: error.to_string(),
                }
            })?,
            event,
            summary: None,
            zipballs: None,
            token: None,
            sink: LogSink::from(io::stdout()),
            workspace,
            temp,
            expressions: None,
        })
    }

    /// Makes `github.token` this token, which the log never shows.
    #[must_use]
    pub fn with_token(mut self, token: SecretString) -> Self {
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

    /// Evaluates expressions with this helper.
    #[must_use]
    pub fn with_expressions(mut self, helper: ExpressionHelper) -> Self {
        self.expressions = Some(helper);
        self
    }
}
