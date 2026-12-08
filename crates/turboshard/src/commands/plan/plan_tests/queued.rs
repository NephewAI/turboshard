//! Properties of a profile whose only pool is a full fixed fleet, which queues
//! or stops.

use bolero::check;
use bolero_generator::TypeGenerator;
use serde_json::Value;

use super::helpers::plan_workspaces::{
    Failure, FleetPlace, FleetServing, PlanCase, PlanSetup, PlanWorkspace,
    RUN_TOKEN,
};

/// What the pool of the full fleet does when it has no free runner.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum QueueFullness {
    /// The shards wait for a runner.
    Queue,
    /// The plan stops with an error.
    Fail,
}

impl QueueFullness {
    /// Builds the config, whose one pool is a fleet that GitHub refuses to
    /// list.
    fn queued_config(self) -> String {
        let on_full = match self {
            Self::Queue => "queue",
            Self::Fail => "fail",
        };
        format!(
            "tasks: [build, test]\npools:\n  f0:\n    \
             runs-on: label-0\n    on-full: {on_full}\n    capacity: \
             {{ repo-runners: true }}\n"
        )
    }
}

#[test]
fn a_full_fleet_queues_its_shards_with_a_note_or_stops_the_plan() {
    check!()
        .exhaustive()
        .with_type::<QueueFullness>()
        .for_each(|full| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            case.write(".github/turboshard.yml", &full.queued_config())?;
            case.serve_fleet(
                FleetPlace::Repository,
                RUN_TOKEN,
                &FleetServing::Refused,
            );
            let attempt = case.attempt_plan(&PlanSetup::for_run(6001))?;
            match (full, attempt) {
                (QueueFullness::Queue, Ok(outcome)) => {
                    let notes = outcome.file.pointer("/notes");
                    assert_eq!(
                        notes.and_then(Value::as_array).map(Vec::len),
                        Some(1)
                    );
                    assert!(outcome.summary.contains("queue on `f0`"));
                }
                (QueueFullness::Fail, Err(_)) => {}
                (_, other) => {
                    return Err(Failure::msg(format!("{other:?}")));
                }
            }
            Ok::<(), Failure>(())
        });
}
