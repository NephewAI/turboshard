//! Generated workspaces, the mock servers, and plans run against them.

mod case;
mod case_env;
mod case_fleets;
mod case_github;
mod case_run;
mod case_stored;
mod failure;
mod file_view;
mod no_setups;
mod outcome;
mod package;
mod repo;
mod setup;
mod unwritable;
mod workspace;

pub(super) use self::case::PlanCase;
pub(super) use self::case_fleets::{
    FleetPlace, FleetServing, ListedRunner, RUN_TOKEN, RunnerLabel,
};
pub(super) use self::case_stored::StoreCacheState;
pub(super) use self::failure::{Attempt, Failure, find_failure_place};
pub(super) use self::outcome::PlanOutcome;
pub(super) use self::setup::PlanSetup;
pub(super) use self::workspace::{CONFIG, PlanWorkspace};
pub(super) use crate::tests::support::CaseBudget;
