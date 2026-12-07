//! This module holds what a shard's setups read from the run: the contexts, the
//! log sink and the output targets.

mod base_env;
mod context_values;
mod expression_helper;
mod log_sink;
mod run_context;
mod runner_context;

use crate::SetupError;
use crate::fetch::ZipballSource;
use secrecy::SecretString;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::{fmt, io};

pub use base_env::BaseEnv;
pub use expression_helper::ExpressionHelper;
pub use log_sink::LogSink;
pub use run_context::{RunContext, RunNumber};
pub use runner_context::{
    RunnerArch, RunnerContext, RunnerDebug, RunnerOs, RunnerValueError,
};

pub(super) use base_env::ProcessEnv;

/// # Setup Contexts
///
/// Everything that a shard's setups read from the run, and the places where
/// their output goes. Build it with [`SetupContexts::new`] and the `with_*`
/// methods.
#[derive(Clone)]
pub struct SetupContexts {
    /// The run's `GITHUB_*` values.
    pub(super) run: RunContext,
    /// The runner's `RUNNER_*` values.
    pub(super) runner: RunnerContext,
    /// The environment that steps start from.
    pub(super) env: BaseEnv,
    /// The matrix entry of the shard, as JSON.
    pub(super) matrix: Value,
    /// The event payload, or `null` when the run has none.
    pub(super) event: Value,
    /// The file that receives each step's `GITHUB_STEP_SUMMARY`, if any.
    pub(super) summary: Option<PathBuf>,
    /// The source that downloads remote actions, if any.
    pub(super) zipballs: Option<Arc<dyn ZipballSource>>,
    /// Where the log lines of the setups go.
    pub(super) sink: LogSink,
    /// The `github-token` of the run step, which `github.token` reads.
    pub(super) token: Option<SecretString>,
    /// The directory where steps run.
    pub(super) workspace: PathBuf,
    /// The directory where steps keep their files.
    pub(super) temp: PathBuf,
    /// The Node helper that evaluates expressions, if any.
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
    /// # Setup Contexts Constructor
    ///
    /// Creates the contexts of a shard from the environment of the run step. It
    /// reads the event file named by the run, when there is one.
    pub fn new(
        run: RunContext,
        runner: RunnerContext,
        env: BaseEnv,
        matrix: &impl Serialize,
        (workspace, temp): (PathBuf, PathBuf),
    ) -> Result<Self, SetupError> {
        let event = run.read_event()?;
        Ok(Self {
            run,
            runner,
            env,
            matrix: serde_json::to_value(matrix).map_err(|error| {
                SetupError::BadMatrixEntry {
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

    /// # Github Token Setter
    ///
    /// Makes `github.token` this token. The log never shows it.
    #[must_use]
    pub fn with_token(mut self, token: SecretString) -> Self {
        self.token = Some(token);
        self
    }

    /// # Zipball Source Setter
    ///
    /// Downloads remote actions from this source.
    #[must_use]
    pub fn with_zipballs(mut self, zipballs: Arc<dyn ZipballSource>) -> Self {
        self.zipballs = Some(zipballs);
        self
    }

    /// # Step Summary Setter
    ///
    /// Appends each step's `GITHUB_STEP_SUMMARY` to this file.
    #[must_use]
    pub fn with_summary(mut self, summary: PathBuf) -> Self {
        self.summary = Some(summary);
        self
    }

    /// # Log Sink Setter
    ///
    /// Prints the logs to this sink.
    #[must_use]
    pub fn with_sink(mut self, sink: LogSink) -> Self {
        self.sink = sink;
        self
    }

    /// # Expression Helper Setter
    ///
    /// Evaluates expressions with this helper.
    #[must_use]
    pub fn with_expressions(mut self, helper: ExpressionHelper) -> Self {
        self.expressions = Some(helper);
        self
    }
}
