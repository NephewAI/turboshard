//! What a probe found, in the planner's types.

use turboshard_plan::{Activity, Connection, Label, Probed, RunnerState};

use crate::actions::api::fleet::FleetAnswer;
use crate::actions::api::{Activity as RunnerActivity, Presence, Runner};

impl From<FleetAnswer> for Probed {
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

impl From<Runner> for RunnerState {
    fn from(runner: Runner) -> Self {
        let state = runner.state;
        Self {
            presence: match state.presence {
                Presence::Online => Connection::Online,
                Presence::Offline => Connection::Offline,
            },
            activity: match state.activity {
                RunnerActivity::Idle => Activity::Idle,
                RunnerActivity::Busy => Activity::Busy,
            },
            labels: state
                .labels
                .into_iter()
                .map(|l| Label::from(l.0))
                .collect(),
        }
    }
}
