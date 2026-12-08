//! Shared test code with generated workspaces, mock servers and plans run
//! against them.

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

pub(crate) use self::case::PlanCase;
pub(crate) use self::case_fleets::{
    FleetPlace, FleetServing, ListedRunner, RUN_TOKEN, RunnerLabel,
};
pub(crate) use self::case_stored::StoreCacheState;
pub(crate) use self::failure::{
    Attempt, Failure, PlanFailure, capture_annotations,
};
pub(crate) use self::outcome::PlanOutcome;
pub(crate) use self::setup::PlanSetup;
pub(crate) use self::workspace::{CONFIG, PlanWorkspace};
