//! Generated workspaces, the mock servers, and plans run against them.

mod case;
mod case_env;
mod case_fleets;
mod case_github;
mod case_run;
mod case_stored;
mod failure;
mod file_view;
mod json;
mod mocks;
mod no_setups;
mod outcome;
mod package;
mod repo;
mod setup;
mod unwritable;
mod workspace;

pub(super) use self::case::Case;
pub(super) use self::case_fleets::{Listed, RUN_TOKEN, Served, Tag, Where};
pub(super) use self::case_stored::Cache;
pub(super) use self::failure::{Attempt, Failure, placed};
pub(super) use self::json::Json;
pub(super) use self::outcome::Outcome;
pub(super) use self::setup::Setup;
pub(super) use self::workspace::{CONFIG, Workspace};
pub(super) use crate::tests::support::CaseBudget;
