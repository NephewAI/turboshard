//! The test support that the scenarios of this crate share.

pub(crate) mod block_on_case;
mod git_clone;
mod shard_runs;
mod workspace_spec;
mod written_workspace;

pub(crate) use block_on_case::block_on_case;
pub(crate) use git_clone::{GitClone, commit_all};
pub(crate) use shard_runs::{
    NoSetups, RecordingSetups, build_hashed_entry, build_timed_entry,
    run_quietly,
};
pub(crate) use workspace_spec::{
    EditPlace, FAILING_BUILD, FAILING_TEST, PASSING, PackageSpec, SCRIPTLESS,
    build_chain, build_fan_in,
};
pub(crate) use written_workspace::{WrittenWorkspace, open_case_number};
