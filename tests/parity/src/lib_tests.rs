//! The shared walk against turbo's stock walk.

use bolero::check;

use super::*;

mod helpers;

#[test]
fn the_shared_walk_matches_the_disk_walk_for_every_corpus_key() {
    let cases = helpers::corpus_repositories::build_corpus();
    check!()
        .with_generator(0..cases.len())
        .exhaustive()
        .for_each(|index| {
            cases.get(*index).map_or(Ok(()), ParityCase::check_walks)
        });
}

#[test]
fn task_hashes_are_the_same_through_both_walks_for_every_corpus_case() {
    let cases = helpers::corpus_repositories::build_corpus();
    check!()
        .with_generator(0..cases.len())
        .exhaustive()
        .for_each(|index| {
            cases.get(*index).map_or(Ok(()), ParityCase::check_hashes)
        });
}

#[test]
fn the_shared_walk_matches_the_disk_walk_on_generated_trees() {
    check!()
        .with_type::<(FixtureTree, InputKey)>()
        .for_each(|(tree, key)| tree.compare_walks(*key).map(drop));
}

#[test]
fn a_tree_without_links_is_always_answered_from_memory() {
    check!()
        .with_type::<(FixtureTree, InputKey)>()
        .for_each(|(tree, key)| {
            if key.walks_below_a_file() {
                Ok(())
            } else {
                match tree.without_links().compare_walks(*key)? {
                    WalkAgreement::Memory => Ok(()),
                    WalkAgreement::Disk => Err(ParityError::Disagree(format!(
                        "{key} fell back to the disk"
                    ))),
                }
            }
        });
}

#[test]
fn task_hashes_are_the_same_through_both_walks_on_generated_workspaces() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(30)
        .for_each(FixtureWorkspace::check_hashes);
}
