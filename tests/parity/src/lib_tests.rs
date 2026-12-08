//! The shared walk against turbo's stock walk.

use bolero::check;
use rstest::rstest;

use super::*;

mod helpers;

#[rstest]
#[case::basic_monorepo("basic_monorepo")]
#[case::dir_globs("dir_globs")]
#[case::global_deps("global_deps")]
#[case::global_inputs("global_inputs")]
#[case::nested_packages_fixture("nested_packages")]
#[case::shared_file_deps("monorepo_with_shared_file_deps")]
#[case::composable_config("composable_config")]
#[case::task_dependencies("task_dependencies")]
#[case::task_hash("task_hash")]
#[case::task_tags_extends("task_tags_extends")]
#[case::task_extends("task_extends")]
#[case::root_deps("root_deps")]
#[case::single_package("single_package")]
#[case::affected_tasks_inputs("affected_tasks_inputs")]
#[case::kitchen_sink("kitchen-sink")]
#[case::gitignored_inputs("gitignored inputs")]
#[case::symlinks_inside("symlinks inside")]
#[case::symlinks_outside_and_dangling("symlinks outside and dangling")]
#[case::nested_packages("nested packages")]
#[case::dotfiles("dotfiles")]
#[case::negations("negations")]
#[case::unicode_names("unicode names")]
fn the_shared_walk_and_the_task_hashes_match_the_stock_walk_for_a_corpus_case(
    #[case] name: &str,
) {
    let case = ParityCase::build_named(name).unwrap();
    case.check_walks().unwrap();
    case.check_hashes().unwrap();
}

#[test]
fn every_corpus_case_has_a_row_above() {
    assert_eq!(ParityCase::corpus_names().len(), 22);
}

#[test]
fn the_shared_walk_matches_the_disk_walk_on_generated_trees() {
    check!()
        .with_type::<(FixtureTree, InputKey)>()
        .with_iterations(100)
        .for_each(|(tree, key)| {
            tree.compare_walks(*key)?;
            if key.walks_below_a_file() {
                return Ok(());
            }
            match tree.without_links().compare_walks(*key)? {
                WalkAgreement::Memory => Ok(()),
                WalkAgreement::Disk => Err(ParityError::Disagree(format!(
                    "{key} on a tree without links fell back to the disk"
                ))),
            }
        });
}

#[test]
fn task_hashes_are_the_same_through_both_walks_on_generated_workspaces() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(15)
        .for_each(FixtureWorkspace::check_hashes);
}
