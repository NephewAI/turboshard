//! This module holds the scratch repository that the tests run setups in, with
//! real `bash` and `node`.

mod action_metadata;
mod block_on_future;
mod cancelled_case;
mod capability_picks;
mod contract_case;
mod copy_actions;
mod debug_vars;
mod failing_setups;
mod fetched_case;
mod file_commands;
mod find_expression_helper;
mod grouped_log;
mod hook_case;
mod identity_case;
mod inline_post_case;
mod ordered_case;
mod output_capture;
mod passthrough_case;
mod post_chain_case;
mod post_if;
mod remote_kind;
mod runner_matrix;
mod scene_builder;
mod served_archives;
mod setup_defect;
mod start_setups;
mod step_summaries;
mod test_repo;
mod test_setup_recipes;
mod tolerant_setup;
mod unpack_cases;
mod vanished_files;
mod zip_archives;

pub(crate) use action_metadata::ActionMetadata;
pub(crate) use block_on_future::block_on_future;
pub(crate) use cancelled_case::CancelledCase;
pub(crate) use contract_case::ContractCase;
pub(crate) use debug_vars::DebugVars;
pub(crate) use failing_setups::FailingSetups;
pub(crate) use fetched_case::FetchedCase;
pub(crate) use file_commands::FileCommands;
pub(crate) use find_expression_helper::find_expression_helper;
pub(crate) use grouped_log::GroupedLog;
pub(crate) use hook_case::HookCase;
pub(crate) use identity_case::IdentityCase;
pub(crate) use inline_post_case::{InlinePostCase, PostOrderCase};
pub(crate) use ordered_case::OrderedCase;
pub(crate) use passthrough_case::PassthroughCase;
pub(crate) use post_chain_case::PostChainCase;
pub(crate) use runner_matrix::RunnerMatrix;
pub(crate) use scene_builder::SceneBuilder;
pub(crate) use setup_defect::SetupDefect;
pub(crate) use step_summaries::StepSummaries;
pub(crate) use test_repo::TestRepo;
pub(crate) use tolerant_setup::TolerantSetup;
pub(crate) use unpack_cases::{
    check_concurrent_unpacks, check_keeps_mode_bits, check_unpack_and_reuse,
    check_unpack_onto_file,
};
pub(crate) use vanished_files::VanishedFiles;
