//! What a shard's setups read from the run: the contexts, and where output goes.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;

use super::expr::Value;
use super::scope::Effects;
use crate::actions::api::GitHub;
use crate::environment::{
    Reason, RunContext, RunnerArch, RunnerContext, RunnerOs, VarName, VarValue,
};

/// Why the contexts couldn't be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContextError {
    /// `GITHUB_WORKSPACE` is unset.
    #[error("GITHUB_WORKSPACE isn't set, so there is nowhere to run setups")]
    NoWorkspace,
    /// `RUNNER_TEMP` is unset.
    #[error("RUNNER_TEMP isn't set, so setups have nowhere to put their files")]
    NoTemp,
    /// The event file isn't JSON.
    #[error("couldn't read the event file: {reason}")]
    Event {
        /// What went wrong.
        reason: Reason,
    },
    /// The matrix entry didn't serialize.
    #[error("the shard entry isn't JSON: {reason}")]
    Matrix {
        /// What went wrong.
        reason: Reason,
    },
}

/// The shard's matrix entry, as the `matrix` context reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix(pub serde_json::Value);

/// The environment setups inherit: the run step's own, every variable.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct BaseEnv(pub BTreeMap<VarName, VarValue>);

/// The environment a process starts with.
pub(super) type ProcessEnv = BTreeMap<VarName, VarValue>;

/// Where a setup's group of log lines goes, whole, so groups never interleave.
#[derive(Clone)]
pub struct Sink(Arc<Mutex<Writer>>);

/// Anything logs can be written to.
type Writer = Box<dyn Write + Send>;

/// Everything `Setups` reads from the run.
#[derive(Clone)]
pub struct Contexts {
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
    pub(super) github: Option<GitHub>,
    /// Where logs go.
    pub(super) sink: Sink,
    /// The checkout.
    pub(super) workspace: PathBuf,
    /// Where steps keep their files.
    pub(super) temp: PathBuf,
}

impl fmt::Debug for BaseEnv {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "BaseEnv({} variables)", self.0.len())
    }
}

impl FromIterator<(VarName, VarValue)> for BaseEnv {
    fn from_iter<I: IntoIterator<Item = (VarName, VarValue)>>(
        pairs: I,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }
}

impl fmt::Debug for Sink {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Sink")
    }
}

impl fmt::Debug for Contexts {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Contexts")
            .field("workspace", &self.workspace)
            .finish_non_exhaustive()
    }
}

impl Matrix {
    /// The matrix entry of anything that serializes, such as the planner's `MatrixEntry`.
    pub fn of<T: Serialize>(entry: &T) -> Result<Self, ContextError> {
        serde_json::to_value(entry).map(Self).map_err(|error| {
            ContextError::Matrix {
                reason: Reason::from(error.to_string()),
            }
        })
    }
}

impl Sink {
    /// Writes to stdout, where the runner reads workflow commands.
    #[must_use]
    pub fn stdout() -> Self {
        Self::to(io::stdout())
    }

    /// Writes to any writer, such as `protocol::Capture`.
    pub fn to(writer: impl Write + Send + 'static) -> Self {
        Self(Arc::new(Mutex::new(Box::new(writer))))
    }

    /// Writes the text as one piece.
    pub(super) fn put(&self, text: &str) {
        let mut writer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        writer.write_all(text.as_bytes()).ok();
        writer.flush().ok();
    }
}

impl Contexts {
    /// The contexts for a shard from the run step's whole env; reads the event file.
    pub fn new(
        run: RunContext,
        runner: RunnerContext,
        env: BaseEnv,
        matrix: &Matrix,
    ) -> Result<Self, ContextError> {
        let workspace =
            run.workspace.clone().ok_or(ContextError::NoWorkspace)?;
        let temp = runner.temp.clone().ok_or(ContextError::NoTemp)?;
        let event = Self::read_event(run.event_path.as_deref())?;
        Ok(Self {
            run,
            runner,
            env,
            matrix: Value::from_json(&matrix.0),
            event,
            summary: None,
            github: None,
            sink: Sink::stdout(),
            workspace,
            temp,
        })
    }

    /// The event payload, `null` when the run has none.
    fn read_event(path: Option<&Path>) -> Result<Value, ContextError> {
        let Some(path) = path.filter(|path| path.is_file()) else {
            return Ok(Value::Null);
        };
        let wrong = |reason: String| ContextError::Event {
            reason: Reason::from(reason),
        };
        let text =
            std::fs::read_to_string(path).map_err(|e| wrong(e.to_string()))?;
        let json =
            serde_json::from_str(&text).map_err(|e| wrong(e.to_string()))?;
        Ok(Value::from_json(&json))
    }

    /// Downloads remote actions with this client.
    #[must_use]
    pub fn with_github(mut self, github: GitHub) -> Self {
        self.github = Some(github);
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
    pub fn with_sink(mut self, sink: Sink) -> Self {
        self.sink = sink;
        self
    }

    /// The `github` context.
    pub(super) fn github_value(&self) -> Value {
        let run = &self.run;
        Value::object([
            ("action_path", Value::Null),
            ("api_url", Value::shown(run.api_url.as_ref())),
            ("event", self.event.clone()),
            ("event_name", Value::shown(run.event_name.as_ref())),
            (
                "event_path",
                Value::shown(
                    run.event_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .as_ref(),
                ),
            ),
            ("head_ref", Value::shown(run.head_ref.as_ref())),
            ("ref", Value::shown(run.git_ref.as_ref())),
            ("ref_name", Value::shown(run.ref_name.as_ref())),
            ("repository", Value::shown(run.repository.as_ref())),
            (
                "run_attempt",
                Value::shown(run.run_attempt.map(|n| n.0).as_ref()),
            ),
            ("run_id", Value::shown(run.run_id.map(|n| n.0).as_ref())),
            ("server_url", Value::shown(run.server_url.as_ref())),
            ("sha", Value::shown(run.sha.as_ref())),
            ("workflow_ref", Value::shown(run.workflow_ref.as_ref())),
            ("workspace", Value::text(&self.workspace.display())),
        ])
    }

    /// The `runner` context.
    pub(super) fn runner_value(&self) -> Value {
        let runner = &self.runner;
        let os = runner.os.map(|os| match os {
            RunnerOs::Linux => "Linux",
            RunnerOs::Windows => "Windows",
            RunnerOs::MacOs => "macOS",
        });
        let arch = runner.arch.map(|arch| match arch {
            RunnerArch::X86 => "X86",
            RunnerArch::X64 => "X64",
            RunnerArch::Arm => "ARM",
            RunnerArch::Arm64 => "ARM64",
        });
        let text = |value: Option<&str>| value.map_or(Value::Null, Value::text);
        let tool_cache =
            runner.tool_cache.as_ref().map(|p| p.display().to_string());
        Value::object([
            ("os", text(os)),
            ("arch", text(arch)),
            ("name", text(runner.name.as_ref().map(AsRef::as_ref))),
            ("temp", Value::text(&self.temp.display())),
            ("tool_cache", text(tool_cache.as_deref())),
        ])
    }
}

impl Contexts {
    /// The `env` context: the run's variables, then what setups exported.
    pub(super) fn env_value(&self, effects: &Effects) -> Value {
        let base = self
            .env
            .0
            .iter()
            .map(|(k, v)| (k.to_string(), Value::text(v)));
        let added = effects
            .env
            .iter()
            .map(|(k, v)| (k.to_string(), Value::text(v)));
        Value::object(base.chain(added))
    }

    /// A process's env before a step adds its own: the run's, then the setups'.
    pub(super) fn process_env(&self, effects: &Effects) -> ProcessEnv {
        let mut env = self.env.0.clone();
        let shown = |path: &Path| VarValue::from(path.display().to_string());
        env.entry(VarName::from("GITHUB_WORKSPACE"))
            .or_insert_with(|| shown(&self.workspace));
        env.entry(VarName::from("RUNNER_TEMP"))
            .or_insert_with(|| shown(&self.temp));
        env.extend(effects.env.iter().map(|(k, v)| {
            (VarName::from(k.to_string()), VarValue::from(v.to_string()))
        }));
        if !effects.path.is_empty() {
            let path = VarName::from("PATH");
            let dirs =
                effects.path.iter().rev().map(|d| d.display().to_string());
            let old = env.get(&path).map(ToString::to_string);
            let joined = dirs.chain(old).collect::<Vec<_>>().join(":");
            env.insert(path, VarValue::from(joined));
        }
        env
    }
}
