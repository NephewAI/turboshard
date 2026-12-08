//! A shard run by the real binary, stopped by SIGTERM.

mod alive;
#[path = "../../../../src/commands/commands_tests/helpers/git_commit.rs"]
mod git_commit;
mod running;
mod slow;
mod termination;
mod workspace;

use self::alive::AliveProcess;
use self::git_commit::init_and_commit;
use self::running::RunningShard;
pub use self::slow::SlowTask;
pub use self::termination::TerminationCase;
use self::workspace::SleepyWorkspace;
