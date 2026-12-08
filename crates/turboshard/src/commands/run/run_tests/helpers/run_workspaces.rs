//! Shared test code with generated workspaces and the run command over them.

mod broken;
mod checkout;
mod hosted;
mod hosted_run;
mod package;
mod repo;
mod scenarios;
pub(crate) mod shard;
mod written;

pub(crate) use self::broken::BrokenFile;
pub(crate) use self::checkout::{WorkspaceClone, has_shard_passed};

pub(crate) use self::hosted::{CancelAnswer, RunEvent};
pub(crate) use self::package::{
    CheckOutcome, EditPlace, FileEdit, PackageSpec, TaskNeed,
};
pub(crate) use self::repo::GeneratedRepo;
pub(crate) use self::scenarios::RunScenarios;
pub(crate) use self::shard::list_shard_entry;
pub(crate) use self::written::WrittenWorkspace;
pub(crate) use crate::commands::commands_tests::helpers::CaseError;
