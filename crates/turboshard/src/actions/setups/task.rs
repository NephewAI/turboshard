//! One setup's task: wait for what it inherits, run, publish.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::watch;
use turboshard_plan::{CapName, Milliseconds};

use super::failure::RunError;
use super::log::Log;
use super::ready::{Ready, Settled};
use super::runner::{Frame, Run, Shared};
use super::scope::{Effects, Scope};
use super::spec::{Setup, SetupBody};
use super::status::{Timing, Timings};
use super::stepspec::StepSpec;
use crate::readiness::{Exports, SetupFailed, SetupReason};

/// One setup's task.
pub(super) struct SetupTask {
    /// The capability.
    pub(super) capability: CapName,
    /// Its recipe.
    pub(super) setup: Arc<Setup>,
    /// The setups it inherits from, in merge order.
    pub(super) waits: Vec<(CapName, Ready)>,
    /// What the shard shares.
    pub(super) shared: Arc<Shared>,
    /// Where its result goes.
    pub(super) result: watch::Sender<Settled>,
    /// Where its times go.
    pub(super) timings: Timings,
}

impl SetupTask {
    /// Waits for the setups it inherits from, runs, and publishes the result.
    pub(super) async fn run(self) {
        let outcome = match self.inherit().await {
            Ok(inherited) => self.execute(inherited).await,
            Err(failed) => Err(failed),
        };
        self.result.send_replace(Some(outcome));
    }

    /// What the setups it waited for left, or why it can't start.
    async fn inherit(&self) -> Result<Effects, SetupFailed> {
        let mut inherited = Effects::default();
        for (cap, ready) in &self.waits {
            match ready.clone().settle(cap.clone()).await {
                Ok(exports) => inherited.layer(&Effects {
                    env: exports.env,
                    path: exports.path,
                }),
                Err(failed) => {
                    return Err(SetupFailed {
                        capability: self.capability.clone(),
                        reason: SetupReason::from(format!(
                            "`{cap}` failed first: {}",
                            failed.reason
                        )),
                    });
                }
            }
        }
        Ok(inherited)
    }

    /// Runs the steps, prints the group, and returns what they exported.
    async fn execute(
        &self,
        inherited: Effects,
    ) -> Result<Exports, SetupFailed> {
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
        self.time(started);
        let own = Shared::lock(&scope).own.clone();
        match result {
            Ok(()) => Ok(Exports {
                env: own.env,
                path: own.path,
            }),
            Err(error) => Err(SetupFailed {
                capability: self.capability.clone(),
                reason: SetupReason::from(error.to_string()),
            }),
        }
    }

    /// Runs the setup's steps.
    async fn steps(&self, run: &mut Run) -> Result<(), RunError> {
        let specs: Vec<StepSpec> = match &self.setup.body {
            SetupBody::Action(used) => {
                vec![StepSpec::action(&self.capability, used)]
            }
            SetupBody::Steps(steps) => steps
                .iter()
                .map(StepSpec::from_job)
                .collect::<Result<_, _>>()
                .map_err(|reason| RunError::Io {
                    what: reason,
                    source: std::io::Error::other("a step a setup can't run"),
                })?,
        };
        let frame = Frame::top(Arc::clone(&self.shared.steps));
        run.steps(&specs, &frame).await
    }

    /// Notes when the setup started and finished.
    fn time(&self, started: Duration) {
        let millis = |d: Duration| {
            Milliseconds(u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        };
        Shared::lock(&self.timings).insert(
            self.capability.clone(),
            Timing {
                capability: self.capability.clone(),
                started: millis(started),
                ready: millis(self.shared.began.elapsed()),
            },
        );
    }
}
