//! This module starts a background step in a task of its own.

use std::sync::{Arc, Mutex};

use tokio::sync::Semaphore;

use super::{FinishedStep, StartedStep};
use crate::SetupError;
use crate::expr::ExprContext;
use crate::runner::log::RunLog;
use crate::runner::ready::ReadyStep;
use crate::runner::scope::CapabilityScope;
use crate::runner::settled::SettledStep;
use crate::runner::spec::StepSpec;
use crate::runner::{SetupRun, SharedSetupState, StepFrame};
use crate::running::exports::SetupExports;

/// What the task of a background step owns.
struct BackgroundTask {
    /// The run in which the step executes, with a scope and a log of its own.
    child: SetupRun,
    /// The step as the config wrote it.
    spec: StepSpec,
    /// The level of steps that the step belongs to.
    frame: StepFrame,
    /// What the step's expressions read, as they were when the step came up.
    cx: ExprContext,
    /// The label that names the step in logs and errors.
    label: String,
    /// Whether `continue-on-error` lets the step's failure pass.
    tolerate: bool,
    /// Holds a slot for each running step.
    slots: Arc<Semaphore>,
}

impl BackgroundTask {
    /// Waits for a slot, runs the step and returns what it left. A cancel that
    /// comes first ends the task without running the step.
    async fn run_task(mut self) -> FinishedStep {
        let cancel = self.child.cancel.clone();
        let slot = tokio::select! {
            permit = Arc::clone(&self.slots).acquire_owned() => permit.ok(),
            () = cancel.cancelled() => None,
        };
        let result = match &slot {
            Some(_) => {
                let (spec, frame) = (&self.spec, &self.frame);
                let (cx, label) = (&self.cx, &self.label);
                self.child.perform_step_work(spec, frame, cx, label).await
            }
            None => Err(SetupError::Cancelled),
        };
        let exports =
            SharedSetupState::lock_cell(&self.child.scope).own.clone();
        FinishedStep {
            settled: SettledStep::from_result(result, self.tolerate),
            exports,
            log: self.child.log,
        }
    }
}

impl FinishedStep {
    /// Creates the result of a step whose task stopped without finishing.
    pub(super) fn from_stop(label: &str) -> Self {
        Self {
            settled: SettledStep::from_result(
                Err(SetupError::BackgroundStopped {
                    step: label.to_owned(),
                }),
                false,
            ),
            exports: SetupExports::default(),
            log: RunLog::default(),
        }
    }
}

impl SetupRun {
    /// Builds the run for a background step, whose scope starts from what the
    /// setup has now and whose cancel token is its own.
    fn build_background_child(&self) -> Self {
        let inherited = SharedSetupState::lock_cell(&self.scope).view_as_step();
        Self {
            post_scope: Arc::clone(&self.post_scope),
            ..Self::new(
                Arc::clone(&self.shared),
                self.capability.clone(),
                Arc::new(Mutex::new(CapabilityScope {
                    inherited,
                    own: SetupExports::default(),
                })),
                Arc::default(),
            )
        }
    }

    /// Starts the step in a task of its own and returns at once. The step reads
    /// the contexts as they are now and writes its env and path to a scope of
    /// its own, which the setup takes over when a step waits for it.
    pub(in crate::runner) fn start_background(&self, ready: &ReadyStep<'_>) {
        let child = self.build_background_child();
        let cancel = child.cancel.clone();
        let task = BackgroundTask {
            child,
            spec: ready.spec.clone(),
            frame: ready.frame.clone(),
            cx: ready.cx.clone(),
            label: ready.label.clone(),
            tolerate: ready.tolerate,
            slots: Arc::clone(&self.background.slots),
        };
        SharedSetupState::lock_cell(&self.background.started).push(
            StartedStep {
                spec: ready.spec.clone(),
                frame: ready.frame.clone(),
                label: ready.label.clone(),
                cancel,
                task: tokio::spawn(task.run_task()),
            },
        );
    }
}
