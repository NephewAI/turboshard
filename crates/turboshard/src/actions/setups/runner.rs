//! Running a setup's steps: scripts, actions, and what they leave behind.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use futures::future::BoxFuture;
use github_actions_models::action::{Composite, Runs};
use tokio::io::AsyncWriteExt;
use turboshard_plan::{CapName, EnvVar};

use super::action::ActionDir;
use super::context::{Contexts, ProcessEnv};
use super::expr::{ExprContext, ExprText, Status, Value};
use super::failure::RunError;
use super::fetch::Remote;
use super::files::{Finish, Process, StepEffects, StepFiles};
use super::log::Log;
use super::node::PostStep;
use super::scope::{Outcome, ScopeCell, StepMap, StepRecord};
use super::shell::Shell;
use super::spec::{StepId, Target};
use super::stepspec::{StepSpec, StepWork};
use crate::actions::api::RepoSlug;
use crate::actions::protocol::{EntryName, EntryValue};
use crate::environment::{InputName, InputValue, Reason, VarName, VarValue};

/// An action's inputs by name.
pub(crate) type Inputs = BTreeMap<InputName, InputValue>;

/// What a step or action wrote to its outputs.
pub(crate) type Outputs = BTreeMap<EntryName, EntryValue>;

/// What every setup of a shard shares.
pub(crate) struct Shared {
    /// What the run supplies.
    pub(crate) contexts: Contexts,
    /// The `github` context, made once.
    pub(crate) github: Value,
    /// The `runner` context, made once.
    pub(crate) runner: Value,
    /// Every top-level step's result, for `steps.<id>`.
    pub(crate) steps: Arc<Mutex<StepMap>>,
    /// Post steps, in the order they registered.
    pub(crate) posts: Mutex<Vec<PostStep>>,
    /// Numbers the steps' file directories.
    pub(crate) serial: AtomicU64,
    /// When the shard's setups began.
    pub(crate) began: Instant,
}

/// One level of steps: the top of a setup, or a composite action's body.
#[derive(Clone)]
pub(crate) struct Frame {
    /// The results `steps.<id>` reads at this level.
    pub(crate) steps: Arc<Mutex<StepMap>>,
    /// A composite action's inputs.
    pub(crate) inputs: Option<Value>,
    /// Where the running action's files are.
    pub(crate) action_path: Option<PathBuf>,
    /// The env of the `uses` steps around this level.
    pub(crate) env: Vec<(EnvVar, String)>,
}

/// One setup's run.
pub(crate) struct Run {
    /// What the shard shares.
    pub(crate) shared: Arc<Shared>,
    /// The capability.
    pub(crate) capability: CapName,
    /// Its env and path.
    pub(crate) scope: ScopeCell,
    /// Its output so far.
    pub(crate) log: Log,
}

/// A step being run, with what its expressions read.
pub(crate) struct Step<'a> {
    /// What to call it.
    pub(crate) label: &'a StepId,
    /// Its level.
    pub(crate) frame: &'a Frame,
    /// What its expressions read.
    pub(crate) cx: &'a ExprContext,
    /// Its env, evaluated.
    pub(crate) env: Vec<(EnvVar, String)>,
}

impl Shared {
    /// The state for a shard's setups, from what the run supplies.
    pub(crate) fn new(contexts: Contexts) -> Self {
        Self {
            github: contexts.github_value(),
            runner: contexts.runner_value(),
            contexts,
            steps: Arc::default(),
            posts: Mutex::default(),
            serial: AtomicU64::new(0),
            began: Instant::now(),
        }
    }

    /// Locks a mutex, taking what a panicked holder left.
    pub(crate) fn lock<T>(cell: &Mutex<T>) -> MutexGuard<'_, T> {
        cell.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The next serial number.
    pub(crate) fn next(&self) -> u64 {
        self.serial.fetch_add(1, Ordering::Relaxed)
    }
}

impl Frame {
    /// A level with no results yet.
    pub(crate) fn top(steps: Arc<Mutex<StepMap>>) -> Self {
        Self {
            steps,
            inputs: None,
            action_path: None,
            env: Vec::new(),
        }
    }
}

impl Run {
    /// What expressions at `frame` read, judging `success()` by `status`.
    pub(crate) fn expr(&self, frame: &Frame, status: Status) -> ExprContext {
        let effects = Shared::lock(&self.scope).view();
        let contexts = &self.shared.contexts;
        let github = match &frame.action_path {
            Some(path) => self
                .shared
                .github
                .with("action_path", Value::text(&path.display())),
            None => self.shared.github.clone(),
        };
        ExprContext {
            github,
            runner: self.shared.runner.clone(),
            env: contexts.env_value(&effects),
            matrix: contexts.matrix.clone(),
            steps: StepRecord::context(&Shared::lock(&frame.steps)),
            inputs: frame.inputs.clone(),
            status,
            workspace: contexts.workspace.clone(),
        }
    }

    /// The environment of a process: the run's, the setups', then the step's.
    pub(crate) fn process_env(
        &self,
        frame: &Frame,
        step_env: &[(EnvVar, String)],
        files: &StepFiles,
    ) -> ProcessEnv {
        let effects = Shared::lock(&self.scope).view();
        let mut env = self.shared.contexts.process_env(&effects);
        let given = frame.env.iter().chain(step_env);
        env.extend(given.map(|(k, v)| {
            (VarName::from(k.to_string()), VarValue::from(v.as_str()))
        }));
        env.extend(
            files
                .variables()
                .map(|(k, v)| (VarName::from(k), VarValue::from(v))),
        );
        if let Some(path) = &frame.action_path {
            let value = VarValue::from(path.display().to_string());
            env.insert(VarName::from("GITHUB_ACTION_PATH"), value);
        }
        env
    }

    /// Runs `specs` in order; a step after a failure runs only if its `if` says so.
    pub(crate) fn steps<'a>(
        &'a mut self,
        specs: &'a [StepSpec],
        frame: &'a Frame,
    ) -> BoxFuture<'a, Result<(), RunError>> {
        Box::pin(async move {
            let mut status = Status::Success;
            let mut first = None;
            for (index, spec) in specs.iter().enumerate() {
                if let Err(error) = self.step(spec, frame, status, index).await
                {
                    status = Status::Failure;
                    first.get_or_insert(error);
                }
            }
            first.map_or(Ok(()), Err)
        })
    }

    /// Runs one step, recording its result.
    async fn step(
        &mut self,
        spec: &StepSpec,
        frame: &Frame,
        status: Status,
        index: usize,
    ) -> Result<(), RunError> {
        let label = spec.label(index);
        let cx = self.expr(frame, status);
        let default = ExprText::from("success()");
        let wanted =
            cx.condition(spec.condition.as_ref().unwrap_or(&default).as_ref())?;
        if !wanted {
            Self::record(frame, spec, Self::skipped());
            return Ok(());
        }
        let tolerate = match &spec.tolerate {
            Some(text) => cx.condition(text.as_ref())?,
            None => false,
        };
        self.log.note(&format!("step: {label}"));
        let result = self.work(spec, frame, &cx, &label).await;
        self.finish(spec, frame, result, tolerate)
    }

    /// Records a step's result, and decides whether the failure counts.
    fn finish(
        &mut self,
        spec: &StepSpec,
        frame: &Frame,
        result: Result<Outputs, RunError>,
        tolerate: bool,
    ) -> Result<(), RunError> {
        let (outputs, outcome, error) = match result {
            Ok(outputs) => (outputs, Outcome::Success, None),
            Err(error) => (Outputs::new(), Outcome::Failure, Some(error)),
        };
        let conclusion = if tolerate { Outcome::Success } else { outcome };
        Self::record(
            frame,
            spec,
            StepRecord {
                outputs,
                outcome,
                conclusion,
            },
        );
        match error {
            Some(error) if !tolerate => Err(error),
            Some(error) => {
                self.log.note(&format!("ignored: {error}"));
                Ok(())
            }
            None => Ok(()),
        }
    }

    /// A step that didn't run.
    fn skipped() -> StepRecord {
        StepRecord {
            outputs: Outputs::new(),
            outcome: Outcome::Skipped,
            conclusion: Outcome::Skipped,
        }
    }

    /// Files a result under the step's id, if it has one.
    fn record(frame: &Frame, spec: &StepSpec, record: StepRecord) {
        if let Some(id) = &spec.id {
            Shared::lock(&frame.steps).insert(id.clone(), record);
        }
    }

    /// Does what a step says.
    async fn work(
        &mut self,
        spec: &StepSpec,
        frame: &Frame,
        cx: &ExprContext,
        label: &StepId,
    ) -> Result<Outputs, RunError> {
        let env = spec
            .env
            .iter()
            .map(|(k, v)| Ok((k.clone(), cx.interpolate(v.as_ref())?)))
            .collect::<Result<Vec<_>, RunError>>()?;
        let step = Step {
            label,
            frame,
            cx,
            env,
        };
        match &spec.work {
            StepWork::Run {
                script,
                shell,
                directory,
            } => {
                self.script(&step, script, shell.as_ref(), directory.as_ref())
                    .await
            }
            StepWork::Uses { uses, with } => self.uses(&step, uses, with).await,
        }
    }

    /// The shell a step names, or the default.
    fn shell_of(
        step: &Step<'_>,
        shell: Option<&ExprText>,
    ) -> Result<Shell, RunError> {
        Ok(match shell {
            Some(shell) => step
                .cx
                .interpolate(shell.as_ref())?
                .parse()
                .unwrap_or(Shell::Default),
            None => Shell::Default,
        })
    }

    /// Where a step runs: its `working-directory` in the workspace.
    fn directory_of(
        &self,
        step: &Step<'_>,
        directory: Option<&ExprText>,
    ) -> Result<PathBuf, RunError> {
        let workspace = &self.shared.contexts.workspace;
        Ok(match directory {
            Some(dir) => workspace.join(step.cx.interpolate(dir.as_ref())?),
            None => workspace.clone(),
        })
    }

    /// Runs a `run:` step's script in its shell.
    async fn script(
        &mut self,
        step: &Step<'_>,
        script: &ExprText,
        shell: Option<&ExprText>,
        directory: Option<&ExprText>,
    ) -> Result<Outputs, RunError> {
        let text = step.cx.interpolate(script.as_ref())?;
        let shell = Self::shell_of(step, shell)?;
        let directory = self.directory_of(step, directory)?;
        let files =
            StepFiles::create(&self.shared.contexts.temp, self.shared.next())
                .await?;
        let path = files.script(shell.extension());
        tokio::fs::write(&path, text)
            .await
            .map_err(RunError::io(format!("write {}", path.display())))?;
        let env = self.process_env(step.frame, &step.env, &files);
        let process = Process {
            argv: shell.argv(&path),
            directory,
            env,
        };
        Ok(self.exec(files, process, step.label).await?.outputs)
    }

    /// Runs a process, folding what it printed and wrote into the setup.
    pub(crate) async fn exec(
        &mut self,
        files: StepFiles,
        process: Process,
        label: &StepId,
    ) -> Result<StepEffects, RunError> {
        let finish = files.run(process).await;
        let read = files.read().await?;
        self.log.raw(&read.printed);
        self.absorb(&read).await;
        match finish? {
            Finish::Passed => Ok(read),
            Finish::Failed(status) => Err(RunError::Exit {
                step: label.clone(),
                status,
            }),
        }
    }

    /// Adds a step's env and path to the setup's, and its summary to the real one.
    async fn absorb(&self, read: &StepEffects) {
        Shared::lock(&self.scope).own.layer(&read.effects);
        let Some(path) = &self.shared.contexts.summary else {
            return;
        };
        if read.summary.is_empty() {
            return;
        }
        let opened = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .await;
        if let Ok(mut file) = opened {
            file.write_all(read.summary.as_bytes()).await.ok();
        }
    }

    /// Runs a `uses:` step: finds the action, then runs it by kind.
    async fn uses(
        &mut self,
        step: &Step<'_>,
        uses: &StepId,
        with: &[(InputName, ExprText)],
    ) -> Result<Outputs, RunError> {
        let target: Target = uses.as_ref().parse()?;
        let dir = self.locate(&target).await?;
        let action = tokio::task::spawn_blocking(move || ActionDir::read(&dir))
            .await
            .map_err(|e| RunError::Io {
                what: Reason::from("read the action"),
                source: std::io::Error::other(e),
            })??;
        let inputs = Self::inputs(&action, with, step)?;
        self.dispatch(step, &action, inputs, uses).await
    }

    /// The inputs an action sees: its defaults, then what `with` gave.
    fn inputs(
        action: &ActionDir,
        given: &[(InputName, ExprText)],
        step: &Step<'_>,
    ) -> Result<Inputs, RunError> {
        let mut inputs = Inputs::new();
        for (name, input) in &action.action.inputs {
            if let Some(default) = &input.default {
                inputs.insert(
                    InputName::from(name.as_str()),
                    InputValue::from(step.cx.interpolate(default)?),
                );
            }
        }
        for (name, text) in given {
            let value = step.cx.interpolate(text.as_ref())?;
            inputs.insert(name.clone(), InputValue::from(value));
        }
        Ok(inputs)
    }

    /// Where an action's files are, downloading it if need be.
    async fn locate(&self, target: &Target) -> Result<PathBuf, RunError> {
        let contexts = &self.shared.contexts;
        Ok(match target {
            Target::Local(path) => contexts.workspace.join(path.path()),
            Target::Remote {
                owner,
                repo,
                path,
                at,
            } => {
                let remote = Remote {
                    slug: RepoSlug {
                        owner: owner.clone(),
                        name: repo.clone(),
                    },
                    at: at.clone(),
                    github: contexts.github.as_ref(),
                    tool_cache: contexts.runner.tool_cache.as_deref(),
                };
                let root = remote.ensure().await?;
                path.as_ref().map_or(root.clone(), |p| root.join(p.path()))
            }
        })
    }

    /// Runs an action by its kind.
    async fn dispatch(
        &mut self,
        step: &Step<'_>,
        action: &ActionDir,
        inputs: Inputs,
        uses: &StepId,
    ) -> Result<Outputs, RunError> {
        match &action.action.runs {
            Runs::Composite(composite) => {
                self.composite(step, action, composite, &inputs).await
            }
            Runs::JavaScript(js) if js.using.starts_with("node") => {
                self.node(step, action, js, inputs).await
            }
            Runs::JavaScript(js) => Err(RunError::Runtime {
                action: uses.clone(),
                using: Reason::from(js.using.as_str()),
            }),
            Runs::Docker(_) => Err(RunError::Docker {
                action: uses.clone(),
            }),
        }
    }

    /// Runs a composite action's steps, then reads its outputs.
    async fn composite(
        &mut self,
        step: &Step<'_>,
        action: &ActionDir,
        composite: &Composite,
        inputs: &Inputs,
    ) -> Result<Outputs, RunError> {
        let local = Frame {
            steps: Arc::new(Mutex::new(StepMap::new())),
            inputs: Some(Value::object(
                inputs.iter().map(|(k, v)| (k.as_ref(), Value::text(v))),
            )),
            action_path: Some(action.dir.clone()),
            env: step
                .frame
                .env
                .iter()
                .cloned()
                .chain(step.env.iter().cloned())
                .collect(),
        };
        let specs: Vec<StepSpec> =
            composite.steps.iter().map(StepSpec::from_action).collect();
        self.steps(&specs, &local).await?;
        let cx = self.expr(&local, Status::Success);
        let mut outputs = Outputs::new();
        for (name, output) in &action.action.outputs {
            if let Some(value) = &output.value {
                outputs.insert(
                    EntryName::from(name.as_str()),
                    EntryValue::from(cx.interpolate(value)?),
                );
            }
        }
        Ok(outputs)
    }
}
