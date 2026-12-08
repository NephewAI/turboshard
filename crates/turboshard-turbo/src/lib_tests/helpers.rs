//! The helpers that the tests of this module share.

pub(crate) mod block_on_case;
mod case_number;
mod case_runs;
pub(crate) mod git_clone;
pub(crate) mod test_failure;
mod workspace_fixtures;

pub(crate) use case_number::open_case_number;

pub(crate) use block_on_case::block_on_case;
pub(crate) use git_clone::{GitClone, commit_all, run_git};
pub(crate) use test_failure::TestFailure;

pub(crate) use case_runs::*;
pub(crate) use workspace_fixtures::*;
