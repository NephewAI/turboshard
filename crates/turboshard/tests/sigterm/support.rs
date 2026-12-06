//! A shard run by the real binary, stopped by SIGTERM.

mod alive;
mod case_error;
mod git;
mod running;
mod slow;
mod termination;
mod workspace;

use self::alive::AliveProcess;
pub use self::case_error::CaseError;
use self::git::init_and_commit_workspace;
use self::running::RunningShard;
pub use self::slow::SlowTask;
pub use self::termination::TerminationCase;
use self::workspace::SleepyWorkspace;
