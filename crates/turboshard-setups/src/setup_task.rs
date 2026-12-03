//! One setup's task: wait for what it inherits, run, report.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use github_actions_models::workflow::job::Step;
use turboshard_plan::{CapName, DurationMillis};

use super::capability_scope::{CapabilityScope, EnvAndPath};
use super::check::InvalidSetupError;
use super::expr::ConditionStatus;
use super::run_error::RunError;
use super::run_log::RunLog;
use super::runner::{SetupRun, SharedSetupState, StepFrame};
use super::settled_setup::{SettledSetup, SetupFuture};
use super::setup_recipe::{SetupBody, SetupRecipe};
use super::setup_timing::SetupTiming;
use super::step_spec::StepSpec;
use crate::failed_setup_error::FailedSetupError;
use crate::setup_exports::SetupExports;

/// One setup's task.
pub(super) struct SetupTask {
    /// The capability.
    pub(super) capability: CapName,
    /// Its recipe.
    pub(super) setup: Arc<SetupRecipe>,
    /// The setups it inherits from, in merge order.
    pub(super) waits: Vec<(CapName, SetupFuture)>,
    /// What the shard shares.
    pub(super) shared: Arc<SharedSetupState>,
}

impl SetupTask {
    /// Waits for the setups it inherits from, runs, and says how it went.
    pub(super) async fn run_task(self) -> SettledSetup {
        match self.inherit_waited_exports().await {
            Ok(inherited) => self.execute_and_report(inherited).await,
            Err(failed) => SettledSetup {
                timing: None,
                result: Err(failed),
            },
        }
    }

    /// What the setups it waited for left, or why it can't start.
    async fn inherit_waited_exports(
        &self,
    ) -> Result<EnvAndPath, FailedSetupError> {
        let mut inherited = EnvAndPath::default();
        for (cap, ready) in &self.waits {
            match ready.clone().await.result {
                Ok(exports) => {
                    inherited.overlay_later(&EnvAndPath::from(exports));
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

    /// Runs the steps and prints the group; says what they exported and when.
    async fn execute_and_report(&self, inherited: EnvAndPath) -> SettledSetup {
        let began = Instant::now();
        let started = self.shared.began.elapsed();
        let scope = Arc::new(Mutex::new(CapabilityScope {
            inherited,
            own: EnvAndPath::default(),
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
            result: result.map(|()| SetupExports::from(own)).map_err(|error| {
                FailedSetupError {
                    capability: self.capability.clone(),
                    reason: error.to_string(),
                }
            }),
        }
    }

    /// Runs the setup's steps, then queues its post steps for the shard's end.
    async fn run_setup_steps(
        &self,
        run: &mut SetupRun,
    ) -> Result<(), RunError> {
        let (specs, post) = match &self.setup.body {
            SetupBody::Action(used) => (
                vec![StepSpec::build_action_step(&self.capability, used)],
                Vec::new(),
            ),
            SetupBody::Steps { steps, post } => {
                (collect_step_specs(steps)?, collect_step_specs(post)?)
            }
        };
        let frame = StepFrame::from(Arc::clone(&self.shared.steps));
        let result = run
            .run_steps(&specs, &frame, ConditionStatus::Success)
            .await;
        run.queue_steps_post(post);
        result
    }

    /// When the setup started and, now, finished.
    fn measure_timing(&self, started: Duration) -> SetupTiming {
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

/// The steps a config holds, as specs the runner takes.
fn collect_step_specs(
    steps: &[Step],
) -> Result<Vec<StepSpec>, InvalidSetupError> {
    steps
        .iter()
        .map(StepSpec::from_job)
        .collect::<Result<_, _>>()
        .map_err(|reason| InvalidSetupError::Unsupported { reason })
}
