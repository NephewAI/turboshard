//! The binary and SIGTERM: no task process may outlive a cancelled job.

mod support;

use bolero::check;

use self::support::{SlowTask, TerminationCase};

#[test]
fn sigterm_to_a_shard_stops_its_task_processes_within_30_seconds() {
    check!()
        .exhaustive()
        .with_type::<SlowTask>()
        .for_each(|slow| {
            let outcome = TerminationCase(*slow).run_case();
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}
