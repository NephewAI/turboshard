//! The binary and SIGTERM: no task process may outlive a cancelled job.

mod support;

use bolero::check;

use self::support::{Slow, Termination};

#[test]
fn sigterm_to_a_shard_stops_its_task_processes_within_30_seconds() {
    check!().exhaustive().with_type::<Slow>().for_each(|slow| {
        let outcome = Termination(*slow).run();
        assert!(outcome.is_ok(), "{outcome:?}");
    });
}
