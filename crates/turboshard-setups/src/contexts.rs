//! This module holds what a shard's setups read from the run: the contexts, the
//! log sink and the output targets.

mod base_env;
mod context_values;
mod expression_helper;
mod job_contexts;
mod log_sink;
mod run_context;
mod runner_context;
mod stop_graces;

use crate::SetupError;
use crate::fetch::ZipballSource;
use secrecy::SecretString;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::{fmt, io};
use turboshard_plan::EnvVar;

pub use base_env::BaseEnv;
pub use expression_helper::ExpressionHelper;
pub use job_contexts::JobContexts;
pub use log_sink::LogSink;
pub use run_context::{RunContext, RunNumber};
pub use runner_context::{RunnerContext, RunnerDebug};
pub use stop_graces::StopGraces;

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
    /// The `needs` and `vars` contexts of the shard's job.
    pub(super) job: JobContexts,
    /// How long a cancelled step's process has to exit after each signal.
    pub(super) stop: StopGraces,
    /// The file that receives each step's `GITHUB_STEP_SUMMARY`, if any.
    pub(super) summary: Option<PathBuf>,
    /// The source that downloads remote actions, if any.
    pub(super) zipballs: Option<Arc<dyn ZipballSource>>,
    /// Where the log lines of the setups go.
    pub(super) sink: LogSink,
    /// The `github-token` of the run step, which `github.token` reads.
    pub(super) token: Option<SecretString>,
    /// The Node that runs expressions and JavaScript actions.
    pub(super) expressions: ExpressionHelper,
}

impl fmt::Debug for SetupContexts {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SetupContexts")
            .field("workspace", &self.run.workspace)
            .finish_non_exhaustive()
    }
}

impl SetupContexts {
    /// # Setup Contexts Constructor
    ///
    /// Creates the contexts of a shard from the environment of the run step. It
    /// reads the event file named by the run, when there is one. Steps run in
    /// the run's workspace and keep their files in the runner's temp
    /// directory. `expressions` is the Node that evaluates expressions and
    /// runs JavaScript actions.
    pub fn new(
        run: RunContext,
        runner: RunnerContext,
        env: BaseEnv,
        matrix: Value,
        expressions: ExpressionHelper,
    ) -> Result<Self, SetupError> {
        let event = run.read_event()?;
        Ok(Self {
            run,
            runner,
            env,
            matrix,
            event,
            job: JobContexts::default(),
            stop: StopGraces::default(),
            summary: None,
            zipballs: None,
            token: None,
            sink: LogSink::from(io::stdout()),
            expressions,
        })
    }

    /// # Variable Setter
    ///
    /// Adds a variable to the environment that steps start from.
    #[must_use]
    pub fn with_variable(mut self, name: EnvVar, value: String) -> Self {
        self.env.0.insert(name, value);
        self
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
}
