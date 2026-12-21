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
    let ignored: Vec<_> = candidates
        .iter()
        .filter(|path| found.is_ignored(path))
        .collect();
    assert_eq!(ignored, ["pkg/.turbo", "pkg/coverage"]);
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

#[test]
fn a_directory_that_holds_only_ignored_files_has_nothing_a_checkout_has() {
    let dir = make_repository(&[
        (".gitignore", "node_modules\n"),
        ("old/node_modules/x", "x"),
        ("kept/a.txt", "a"),
        ("fresh/b.txt", "b"),
    ]);
    run_git(dir.path(), &["add", "kept/a.txt"]);
    let candidates: BTreeSet<String> =
        ["old", "kept", "fresh"].map(str::to_owned).into();
    let found = IgnoredNames::ask_git(dir.path(), &candidates);
    assert!(found.is_ignored("old"));
    assert!(!found.is_ignored("kept"));
    assert!(!found.is_ignored("fresh"));
}

#[test]
fn only_paths_git_does_not_track_are_asked_about() {
    bolero::check!()
        .with_type::<(BTreeSet<String>, BTreeSet<String>)>()
        .for_each(|(candidates, tracked)| {
            let asked = IgnoredNames::pick_questions(candidates, tracked);
            let untracked = candidates.iter().filter(|c| !tracked.contains(*c));
            let wanted: BTreeSet<String> = untracked
                .flat_map(|path| [path.clone(), format!("{path}/")])
                .collect();
            assert_eq!(asked, wanted);
        });
}

#[test]
fn tracked_files_and_their_directories_are_listed_among_the_candidates_only() {
    let dir = make_repository(&[("a", "1"), ("d/e/f", "2"), ("c", "3")]);
    run_git(dir.path(), &["add", "a", "d"]);
    let candidates: BTreeSet<String> =
        ["a", "c", "d", "d/e", "d/e/f", "d/g"].map(str::to_owned).into();
    let tracked = list_tracked(dir.path(), &candidates);
    let wanted = ["a", "d", "d/e", "d/e/f"].map(str::to_owned).into();
    assert_eq!(tracked, wanted);
}

#[test]
fn a_directory_that_is_no_repository_tracks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let candidates: BTreeSet<String> = ["a"].map(str::to_owned).into();
    assert!(list_tracked(dir.path(), &candidates).is_empty());
}
