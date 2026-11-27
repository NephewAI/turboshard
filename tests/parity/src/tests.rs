//! The shared walk against turbo's stock walk.

use bolero::check;
use globwalk::TreeSnapshot;
use tempfile::tempdir;
use turbopath::AbsoluteSystemPathBuf;
use turboshard::turbo::graph::{PackageManagerCheck, RequestedTask, Walk};

use super::*;
use crate::{compare::Comparison, corpus::probe, tree::Kind};

fn corpus() -> Vec<ParityCase> {
    let cases = ParityCase::corpus();
    assert!(cases.is_ok(), "{cases:?}");
    cases.unwrap_or_default()
}

fn every_case(
    check: impl Fn(&ParityCase) -> Result<(), ParityError>
    + std::panic::RefUnwindSafe,
) {
    let cases = corpus();
    check!()
        .with_generator(0..cases.len())
        .exhaustive()
        .for_each(|index| cases.get(*index).map_or(Ok(()), &check));
}

#[test]
fn the_shared_walk_matches_the_disk_walk_for_every_corpus_key() {
    every_case(|case| case.walks().map(drop));
}

#[test]
fn the_snapshot_answers_most_corpus_keys_from_memory() {
    let answered: Vec<_> = corpus().iter().map(ParityCase::walks).collect();
    assert!(answered.iter().all(Result::is_ok), "{answered:?}");
    let from_memory: usize = answered.into_iter().flatten().sum();
    assert!(from_memory > 0, "no key was answered from memory");
}

#[test]
fn task_hashes_are_the_same_through_both_walks_for_every_corpus_case() {
    every_case(ParityCase::hashes);
}

fn walk_generated(
    tree: &FixtureTree,
    key: &InputKey,
) -> Result<Agreement, ParityError> {
    let directory = tempdir()?;
    let repo = directory.path().join("repo");
    tree.write_to(&repo, &directory.path().join("outside"))?;
    let root = AbsoluteSystemPathBuf::try_from(repo.as_path())?;
    let snapshot = TreeSnapshot::capture(&root)?;
    Comparison::new(root, &snapshot, "generated".to_owned())
        .key("packages/a", key)
}

#[test]
fn the_shared_walk_matches_the_disk_walk_on_generated_trees() {
    check!()
        .with_type::<(FixtureTree, InputKey)>()
        .for_each(|(tree, key)| walk_generated(tree, key).map(drop));
}

#[test]
fn a_tree_without_links_is_always_answered_from_memory() {
    check!()
        .with_type::<(FixtureTree, InputKey)>()
        .for_each(|(tree, key)| {
            if key.walks_below_a_file() {
                return Ok(());
            }
            let mut tree = tree.clone();
            for entry in &mut tree.entries {
                entry.kind = Kind::File;
            }
            let agreement = walk_generated(&tree, key)?;
            if agreement == Agreement::Memory {
                Ok(())
            } else {
                Err(ParityError::Glob(format!("{key} fell back to the disk")))
            }
        });
}

#[test]
fn task_hashes_are_the_same_through_both_walks_on_generated_workspaces() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(30)
        .for_each(|workspace| {
            let directory = tempdir()?;
            let repo = workspace.write_to(directory.path())?;
            let root = AbsoluteSystemPathBuf::try_from(repo.as_path())?;
            let tasks = vec![RequestedTask::from("check".to_owned())];
            let load = |walk| {
                probe(
                    root.clone(),
                    tasks.clone(),
                    walk,
                    PackageManagerCheck::Skipped,
                )
            };
            let (stock, shared) = (load(Walk::Stock)?, load(Walk::Shared)?);
            let (stock, shared) = (&stock.graph.tasks, &shared.graph.tasks);
            let same = stock.len() == shared.len()
                && stock
                    .iter()
                    .zip(shared)
                    .all(|((ka, a), (kb, b))| ka == kb && a.hash == b.hash);
            if same {
                Ok(())
            } else {
                Err(ParityError::TasksDiffer {
                    case: format!("{workspace:?}"),
                })
            }
        });
}
