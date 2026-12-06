//! What a probe found, in the planner's types.

use turboshard_plan::{
    Label, ProbeResult, RunnerConnection, RunnerJobState, RunnerState,
};

use crate::actions::api::fleet::FleetAnswer;
use crate::actions::api::{RunnerActivity, RunnerPresence, RunnerRecord};

impl From<FleetAnswer> for ProbeResult {
    fn from(answer: FleetAnswer) -> Self {
        match answer {
            FleetAnswer::Runners(runners) => Self::Runners(
                runners.into_iter().map(RunnerState::from).collect(),
            ),
            FleetAnswer::Failed => Self::Failed,
            FleetAnswer::TimedOut => Self::TimedOut,
        }
    }
}

impl From<RunnerRecord> for RunnerState {
    fn from(runner: RunnerRecord) -> Self {
        let state = runner.state;
        Self {
            presence: match state.presence {
                RunnerPresence::Online => RunnerConnection::Online,
                RunnerPresence::Offline => RunnerConnection::Offline,
            },
            activity: match state.activity {
                RunnerActivity::Idle => RunnerJobState::Idle,
                RunnerActivity::Busy => RunnerJobState::Busy,
            },
            labels: state.labels.into_iter().map(Label::from).collect(),
        }
    }
}
