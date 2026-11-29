//! Generated workspaces, and the `run` command over them.

mod broken;
mod check;
mod checkout;
mod edit;
mod ended;
mod hosted;
mod hosted_run;
mod layout;
mod need;
mod package;
mod place;
mod repo;
mod scenarios;
pub(in crate::commands::run) mod shard;
mod written;

pub(crate) use self::broken::BrokenFile;
pub(crate) use self::check::CheckOutcome;
pub(crate) use self::checkout::WorkspaceClone;
pub(crate) use self::edit::FileEdit;
pub(crate) use self::ended::ShardOutcome;
pub(crate) use self::hosted::{CancelAnswer, RunEvent};
pub(crate) use self::need::TaskNeed;
pub(crate) use self::package::PackageSpec;
pub(crate) use self::place::EditPlace;
pub(crate) use self::repo::GeneratedRepo;
pub(crate) use self::scenarios::RunScenarios;
pub(crate) use self::written::WrittenWorkspace;
pub(crate) use crate::commands::tests::support::CaseError;
pub(crate) use crate::tests::support::CaseBudget;
