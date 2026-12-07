//! This module holds the task of one setup, which waits for what it inherits,
//! runs and reports.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use turboshard_plan::CapName;

use crate::SetupError;
use crate::check::recipe::SetupRecipe;
use crate::error::FailedSetupError;
use crate::expr::ConditionStatus;
use crate::runner::log::RunLog;
use crate::runner::scope::CapabilityScope;
use crate::runner::spec::StepSpec;
use crate::runner::{SetupRun, SharedSetupState, StepFrame};
use crate::running::exports::SetupExports;
use crate::running::settled::{SettledSetup, SetupFuture};
use crate::running::timing::SetupTiming;

/// The task of one setup.
pub(super) struct SetupTask {
    /// The capability that the setup provides.
    pub(super) capability: CapName,
    /// The recipe of the setup.
    pub(super) setup: Arc<SetupRecipe>,
    /// The setups that this one inherits from, in merge order.
    pub(super) waits: Vec<(CapName, SetupFuture)>,
    /// The state that the shard shares.
    pub(super) shared: Arc<SharedSetupState>,
}

impl SetupTask {
    /// Waits for the setups that it inherits from, runs, and says how it went.
    pub(super) async fn run_task(self) -> SettledSetup {
        match self.inherit_waited_exports().await {
            Ok(inherited) => self.execute_and_report(inherited).await,
            Err(failed) => SettledSetup {
                timing: None,
                result: Err(failed),
            },
        }
    }

    /// Collects what the waited-for setups left, or reports why this setup
    /// cannot start.
    async fn inherit_waited_exports(
        &self,
    ) -> Result<SetupExports, FailedSetupError> {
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
        let mut run = SetupRun {
            shared: Arc::clone(&self.shared),
            capability: self.capability.clone(),
            scope: Arc::clone(&scope),
            log: RunLog::default(),
        };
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
        let specs = StepSpec::from_job_steps(&self.setup.steps)?;
        let post = StepSpec::from_job_steps(&self.setup.post)?;
        let frame = StepFrame::from(Arc::clone(&self.shared.steps));
        let result = run
            .run_steps(&specs, &frame, ConditionStatus::Success)
            .await;
        run.queue_steps_post(post);
        result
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
