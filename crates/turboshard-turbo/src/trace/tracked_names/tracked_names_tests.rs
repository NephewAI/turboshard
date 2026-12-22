//! Tracked names against a real git repository.

use std::path::Path;
use std::process::Command;

use super::*;
use crate::trace::head::GitHead;

/// Makes a repository holding `files`, and stages the paths in `staged`.
fn make_repository(files: &[&str], staged: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for path in files {
        let target = dir.path().join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, "x").unwrap();
    }
    for args in [&["init", "-q"][..], &[&["add"], staged].concat()] {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    }
    dir
}

/// Lists what the index of `dir` tracks among `candidates`.
fn list_in(dir: &Path, candidates: &BTreeSet<String>) -> TrackedNames {
    let head = GitHead::read_index(dir).ok();
    TrackedNames::list_tracked(head.as_ref(), candidates)
}

#[test]
fn only_paths_git_does_not_track_are_asked_about() {
    bolero::check!()
        .with_type::<(BTreeSet<String>, BTreeSet<String>)>()
        .for_each(|(candidates, tracked)| {
            let asked =
                TrackedNames(tracked.clone()).pick_questions(candidates);
            let untracked = candidates.iter().filter(|c| !tracked.contains(*c));
            let wanted: BTreeSet<String> = untracked
                .flat_map(|path| [path.clone(), format!("{path}/")])
                .collect();
            assert_eq!(asked, wanted);
        });
}

#[test]
fn tracked_files_and_their_directories_are_listed_among_the_candidates_only() {
    let dir = make_repository(&["a", "d/e/f", "c"], &["a", "d"]);
    let candidates: BTreeSet<String> = ["a", "c", "d", "d/e", "d/e/f", "d/g"]
        .map(str::to_owned)
        .into();
    let tracked = list_in(dir.path(), &candidates);
    let wanted = ["a", "d", "d/e", "d/e/f"].map(str::to_owned).into();
    assert_eq!(tracked, TrackedNames(wanted));
}

#[test]
fn a_directory_that_is_no_repository_tracks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let candidates: BTreeSet<String> = ["a"].map(str::to_owned).into();
    let tracked = list_in(dir.path(), &candidates);
    assert_eq!(tracked, TrackedNames::default());
}
