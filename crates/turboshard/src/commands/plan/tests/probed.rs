//! A probed runner, in the planner's types.

use bolero::check;
use turboshard_plan::{Label, RunnerConnection, RunnerJobState, RunnerState};

use crate::actions::api::{
    RunnerActivity as Busy, RunnerPresence, RunnerRecord, RunnerState as Seen,
};

#[test]
fn a_runner_keeps_its_presence_its_activity_and_its_labels() {
    check!()
        .exhaustive()
        .with_type::<(RunnerConnection, RunnerJobState)>()
        .for_each(|(connection, activity)| {
            let presence = match connection {
                RunnerConnection::Online => RunnerPresence::Online,
                RunnerConnection::Offline => RunnerPresence::Offline,
            };
            let busy = match activity {
                RunnerJobState::Idle => Busy::Idle,
                RunnerJobState::Busy => Busy::Busy,
            };
            let runner = RunnerRecord {
                name: "r".to_owned(),
                state: Seen {
                    presence,
                    activity: busy,
                    labels: vec!["x".to_owned()],
                },
            };
            let state = RunnerState::from(runner);
            assert_eq!(state.presence, *connection);
            assert_eq!(state.activity, *activity);
            assert_eq!(state.labels, [Label::from("x")]);
        });
}
