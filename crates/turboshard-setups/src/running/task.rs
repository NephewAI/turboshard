//! This module holds the task of one setup, which waits for what it inherits,
//! runs and reports.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures::future::OptionFuture;
use tokio::sync::watch;
use turboshard_plan::CapName;

use crate::SetupError;
use crate::check::plan::SetupSteps;
use crate::error::FailedSetupError;
use crate::expr::ConditionStatus;
use crate::runner::scope::CapabilityScope;
use crate::runner::{BackgroundSteps, SetupRun, SharedSetupState, StepFrame};
use crate::running::exports::SetupExports;
use crate::running::holds::{HoldState, wait_for_open};
use crate::running::settled::{SettledSetup, SetupFuture};
use crate::running::timing::SetupTiming;

/// The task of one setup.
pub(super) struct SetupTask {
    /// The capability that the setup provides.
    pub(super) capability: CapName,
    /// The recipe of the setup.
    pub(super) setup: Arc<SetupSteps>,
    /// The setups that this one inherits from, in merge order.
    pub(super) waits: Vec<(CapName, SetupFuture)>,
    /// The gate that holds the setup back until the tasks tagged `before:` it
    /// have ended, or `None` when no task does.
    pub(super) hold: Option<watch::Receiver<HoldState>>,
    /// The state that the shard shares.
    pub(super) shared: Arc<SharedSetupState>,
}

impl SetupTask {
    /// Waits for its gate and the setups that it inherits from, runs, and says
    /// how it went.
    pub(super) async fn run_task(self) -> SettledSetup {
        match self.inherit_waited_exports().await {
            Ok(inherited) => self.execute_and_report(inherited).await,
            Err(failed) => SettledSetup {
                timing: None,
                result: Err(failed),
            },
        }
    }

    /// Waits for the tasks that are tagged `before:` this setup, and reports
    /// that the setup cannot start when one of them failed or never ended.
    async fn wait_for_hold(&self) -> Result<(), FailedSetupError> {
        let waiting = self.hold.clone().map(wait_for_open);
        let opened = OptionFuture::from(waiting).await.unwrap_or(true);
        opened.then_some(()).ok_or_else(|| FailedSetupError {
            capability: self.capability.clone(),
            reason: format!(
                "a task tagged `before:{}` failed or never ended, so the \
                 setup did not start",
                self.capability
            ),
        })
    }

    /// Collects what the waited-for setups left, or reports why this setup
    /// cannot start.
    async fn inherit_waited_exports(
        &self,
    ) -> Result<SetupExports, FailedSetupError> {
        self.wait_for_hold().await?;
        let mut inherited = SetupExports::default();
        for (cap, ready) in &self.waits {
            match ready.clone().await.result {
                Ok(exports) => {
                    inherited.overlay_later(&exports);
                }
                Err(failed) => {
                    return Err(FailedSetupError {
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

    /// Runs the steps, prints the group, and returns what the setup exported
    /// and when it ran.
    async fn execute_and_report(
        &self,
        inherited: SetupExports,
    ) -> SettledSetup {
        let began = Instant::now();
        let started = self.shared.began.elapsed();
        let scope = Arc::new(Mutex::new(CapabilityScope {
            inherited,
            own: SetupExports::default(),
        }));
        let background = Arc::new(BackgroundSteps::keeping_cancelled(&[
            &self.setup.steps,
            &self.setup.post,
        ]));
        let mut run = SetupRun::new(
            Arc::clone(&self.shared),
            self.capability.clone(),
            Arc::clone(&scope),
            background,
        );
        let result = self.run_setup_steps(&mut run).await;
        let title = self.capability.to_string();
        let sink = &self.shared.contexts.sink;
        sink.write_piece(&run.log.format_group(&title, began.elapsed()));
        let own = SharedSetupState::lock_cell(&scope).own.clone();
        SettledSetup {
            timing: Some(self.measure_timing(started)),
            result: result.map(|()| own).map_err(|error| FailedSetupError {
                capability: self.capability.clone(),
                reason: error.to_string(),
            }),
        }
    }

    /// Runs the setup's steps and then queues its post steps for the end of the
    /// shard.
    async fn run_setup_steps(
        &self,
        run: &mut SetupRun,
    ) -> Result<(), SetupError> {
        let frame = StepFrame::from(Arc::clone(&self.shared.steps));
        let stepped = run
            .run_steps(&self.setup.steps, &frame, ConditionStatus::Success)
            .await;
        let finished = run.finish_background().await;
        run.queue_steps_post(self.setup.post.clone());
        stepped.and(finished)
    }

    /// Builds the timing of the setup, from its start to now.
    fn measure_timing(&self, started: Duration) -> SetupTiming {
        SetupTiming {
            capability: self.capability.clone(),
            started,
            ready: self.shared.began.elapsed(),
        }
    }
}
