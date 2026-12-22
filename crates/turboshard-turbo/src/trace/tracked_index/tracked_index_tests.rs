//! The shared index snapshot against a real git repository.

use std::process::Command;
use std::sync::Arc;

use rstest::rstest;

use super::*;

/// Runs git in `dir`.
fn run_git(dir: &std::path::Path, args: &[&str]) {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status();
    assert!(status.unwrap().success());
}

/// Makes a repository that has `a` staged and `b` not.
fn make_repository() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), "x").unwrap();
    std::fs::write(dir.path().join("b"), "x").unwrap();
    run_git(dir.path(), &["init", "-q"]);
    run_git(dir.path(), &["add", "a"]);
    dir
}

#[test]
fn an_unchanged_index_is_read_once() {
    let dir = make_repository();
    let index = TrackedIndex::new(dir.path().to_path_buf());
    let first = index.read_current().unwrap();
    let again = index.clone().read_current().unwrap();
    assert!(Arc::ptr_eq(&first, &again));
}

#[rstest]
#[case::the_same_repository(&[])]
#[case::a_linked_worktree(&["worktree", "add", "-q", "linked"])]
fn a_changed_index_is_read_again(#[case] worktree: &[&str]) {
    let dir = make_repository();
    let identity = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-qm", "x"];
    run_git(dir.path(), &[&identity[..], &commit].concat());
    let root = if worktree.is_empty() {
        dir.path().to_path_buf()
    } else {
        run_git(dir.path(), worktree);
        dir.path().join("linked")
    };
    std::fs::write(root.join("c"), "x").unwrap();
    let index = TrackedIndex::new(root.clone());
    assert!(!index.read_current().unwrap().tracks_file("c"));
    run_git(&root, &["add", "c"]);
    assert!(index.read_current().unwrap().tracks_file("c"));
}

#[test]
fn a_directory_that_is_no_repository_has_no_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let index = TrackedIndex::new(dir.path().to_path_buf());
    assert!(index.read_current().is_none());
}
