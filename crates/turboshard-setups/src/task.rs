//! One setup's task: wait for what it inherits, run, report.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use turboshard_plan::{CapName, DurationMillis};

use super::check::SetupProblem;
use super::failure::RunError;
use super::log::Log;
use super::ready::{Capability, Settled};
use super::runner::{Frame, Run, Shared};
use super::scope::{Effects, Scope};
use super::spec::{SetupBody, SetupRecipe};
use super::status::SetupTiming;
use super::stepspec::StepSpec;
use crate::exports::{SetupExports, SetupFailed};

/// One setup's task.
pub(super) struct SetupTask {
    /// The capability.
    pub(super) capability: CapName,
    /// Its recipe.
    pub(super) setup: Arc<SetupRecipe>,
    /// The setups it inherits from, in merge order.
    pub(super) waits: Vec<(CapName, Capability)>,
    /// What the shard shares.
    pub(super) shared: Arc<Shared>,
}

impl SetupTask {
    /// Waits for the setups it inherits from, runs, and says how it went.
    pub(super) async fn run(self) -> Settled {
        match self.inherit().await {
            Ok(inherited) => self.execute(inherited).await,
            Err(failed) => Settled {
                timing: None,
                result: Err(failed),
            },
        }
    }

    /// What the setups it waited for left, or why it can't start.
    async fn inherit(&self) -> Result<Effects, SetupFailed> {
        let mut inherited = Effects::default();
        for (cap, ready) in &self.waits {
            match ready.clone().await.result {
                Ok(exports) => inherited.layer(&Effects::from(exports)),
                Err(failed) => {
                    return Err(SetupFailed {
                        capability: self.capability.clone(),
                        reason: format!(
                            "`{cap}` failed first: {}",
                            failed.reason
                        ),
                    });
                }
            }
        }
        Ok(inherited)
    }

    /// Runs the steps and prints the group; says what they exported and when.
    async fn execute(&self, inherited: Effects) -> Settled {
        let began = Instant::now();
        let started = self.shared.began.elapsed();
        let scope = Arc::new(Mutex::new(Scope {
            inherited,
            own: Effects::default(),
        }));
        let mut run = Run {
            shared: Arc::clone(&self.shared),
            capability: self.capability.clone(),
            scope: Arc::clone(&scope),
            log: Log::default(),
        };
        let result = self.steps(&mut run).await;
        let title = self.capability.to_string();
        let sink = &self.shared.contexts.sink;
        sink.put(&run.log.group(&title, began.elapsed()));
        let own = Shared::lock(&scope).own.clone();
        Settled {
            timing: Some(self.time(started)),
            result: result.map(|()| SetupExports::from(own)).map_err(|error| {
                SetupFailed {
                    capability: self.capability.clone(),
                    reason: error.to_string(),
                }
            }),
        }
    }

    /// Runs the setup's steps.
    async fn steps(&self, run: &mut Run) -> Result<(), RunError> {
        let specs = match &self.setup.body {
            SetupBody::Action(used) => {
                vec![StepSpec::action(&self.capability, used)]
            }
            SetupBody::Steps(steps) => steps
                .iter()
                .map(StepSpec::from_job)
                .collect::<Result<_, _>>()
                .map_err(|reason| SetupProblem::Unsupported { reason })?,
        };
        let frame = Frame::top(Arc::clone(&self.shared.steps));
        run.steps(&specs, &frame).await
    }

    /// When the setup started and, now, finished.
    fn time(&self, started: Duration) -> SetupTiming {
        let millis = |d: Duration| {
            DurationMillis(u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        };
        SetupTiming {
            capability: self.capability.clone(),
            started: millis(started),
            ready: millis(self.shared.began.elapsed()),
        }
    }
}
