//! The binary and SIGTERM: no task process may outlive a cancelled job.

mod alive;
mod git;
mod running;
mod slow;
mod termination;
mod workspace;

use bolero::check;

use self::alive::AliveProcess;
use self::git::init_and_commit_workspace;
use self::running::RunningShard;
use self::slow::SlowTask;
use self::termination::TerminationCase;
use self::workspace::SleepyWorkspace;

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
