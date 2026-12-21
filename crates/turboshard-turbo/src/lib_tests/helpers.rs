//! The test support that the scenarios of this crate share.

mod batch_case;
mod bin_installs;
mod captured_logs;
mod git_clone;
mod shard_runs;
mod trace_shim;
mod workspace_spec;
mod written_workspace;

pub(crate) use batch_case::{BatchCase, CaseSpec};
pub(crate) use bin_installs::{Tail, Tool};
pub(crate) use captured_logs::{capture_logs, read_log_lines};
pub(crate) use git_clone::{GitClone, commit_all};
pub(crate) use shard_runs::{
    NoSetups, RecordingSetups, ScriptedSetups, build_hashed_entry,
    build_quiet_signals, build_timed_entry, run_quietly,
};
pub(crate) use trace_shim::build_shim;
use std::future::Future;
pub(crate) use workspace_spec::{
    EditPlace, FAILING_BUILD, FAILING_TEST, PASSING, PackageSpec, SCRIPTLESS,
    SLOW_BUILD, build_chain, build_fan_in,
};
pub(crate) use written_workspace::{WrittenWorkspace, open_case_number};

/// Drives the async `case` to completion from the synchronous closure of a
/// bolero property.
pub(crate) fn block_on_case<Case: Future>(case: Case) -> Case::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(case)
    })
}
