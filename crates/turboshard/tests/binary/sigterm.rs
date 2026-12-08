//! The binary and SIGTERM: no task process may outlive a cancelled job.

use bolero::check;

use crate::helpers::binary_runner::sigterm::{SlowTask, TerminationCase};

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
