//! Ignored paths against a real git repository.

use std::path::Path;
use std::process::Command;

use super::*;

/// Makes a repository with a `.gitignore` and the files under it.
fn make_repository(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let target = dir.path().join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text).unwrap();
    }
    run_git(dir.path(), &["init", "-q"]);
    dir
}

/// Runs git in `dir`.
fn run_git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn ignored_names_are_found_and_tracked_ones_are_not() {
    let dir = make_repository(&[
        (".gitignore", "coverage/\n.turbo\ntracked.log\n"),
        ("pkg/coverage/a.json", "{}"),
        ("pkg/.turbo/x", "x"),
        ("pkg/src.ts", ""),
        ("tracked.log", "x"),
    ]);
    run_git(dir.path(), &["add", "-f", "tracked.log"]);
    let candidates: BTreeSet<String> =
        ["pkg/coverage", "pkg/.turbo", "pkg/src.ts", "tracked.log"]
            .map(str::to_owned)
            .into();
    let found = IgnoredNames::ask_git(dir.path(), &candidates);
    let wanted: BTreeSet<String> =
        ["pkg/coverage", "pkg/.turbo"].map(str::to_owned).into();
    assert_eq!(found, IgnoredNames(wanted));
}

#[test]
fn a_directory_that_is_no_repository_ignores_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let candidates: BTreeSet<String> = ["a"].map(str::to_owned).into();
    assert_eq!(
        IgnoredNames::ask_git(dir.path(), &candidates),
        IgnoredNames::default()
    );
}

#[test]
fn no_candidates_ask_git_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        IgnoredNames::ask_git(dir.path(), &BTreeSet::new()),
        IgnoredNames::default()
    );
}

#[test]
fn a_child_of_the_root_has_no_leading_slash() {
    assert_eq!(join_child("", "a"), "a");
    assert_eq!(join_child("p", "a"), "p/a");
}
