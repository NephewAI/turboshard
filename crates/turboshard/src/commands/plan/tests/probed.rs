//! A probed runner, in the planner's types.

use bolero::check;
use turboshard_plan::{Activity, Connection, Label, RunnerState};

use crate::actions::api::{
    Activity as Busy, Presence, Runner, RunnerLabel, RunnerName,
    RunnerState as Seen,
};

#[test]
fn a_runner_keeps_its_presence_its_activity_and_its_labels() {
    check!()
        .exhaustive()
        .with_type::<(Connection, Activity)>()
        .for_each(|(connection, activity)| {
            let presence = match connection {
                Connection::Online => Presence::Online,
                Connection::Offline => Presence::Offline,
            };
            let busy = match activity {
                Activity::Idle => Busy::Idle,
                Activity::Busy => Busy::Busy,
            };
            let runner = Runner {
                name: RunnerName("r".to_owned()),
                state: Seen {
                    presence,
                    activity: busy,
                    labels: vec![RunnerLabel("x".to_owned())],
                },
            };
            let state = RunnerState::from(runner);
            assert_eq!(state.presence, *connection);
            assert_eq!(state.activity, *activity);
            assert_eq!(state.labels, [Label::from("x")]);
        });
}
