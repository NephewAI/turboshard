//! Generated workspaces, and the `run` command over them.

mod broken;
mod checkout;
mod edit;
mod ended;
mod hosted;
mod hosted_run;
mod layout;
mod package;
mod repo;
mod scenarios;
pub(crate) mod shard;
mod written;

pub(crate) use self::broken::BrokenFile;
pub(crate) use self::checkout::WorkspaceClone;
pub(crate) use self::edit::{EditPlace, FileEdit};
pub(crate) use self::ended::has_shard_passed;
pub(crate) use self::hosted::{CancelAnswer, RunEvent};
pub(crate) use self::package::{CheckOutcome, PackageSpec, TaskNeed};
pub(crate) use self::repo::GeneratedRepo;
pub(crate) use self::scenarios::RunScenarios;
pub(crate) use self::written::WrittenWorkspace;
pub(crate) use crate::commands::tests::support::CaseError;
pub(crate) use crate::tests::support::CaseBudget;
