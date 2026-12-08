//! The scratch repository that setups run in, and the runs built on it.

pub(crate) mod capability_picks;
pub(crate) mod copy_actions;
pub(crate) mod output_capture;
pub(crate) mod scene_builder;
pub(crate) mod start_setups;
pub(crate) mod test_repo;
pub(crate) mod test_setup_recipes;

pub(crate) use scene_builder::SceneBuilder;
pub(crate) use test_repo::TestRepo;
