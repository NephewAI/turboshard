//! Finishing a trace from an access log, against files on disk.

use std::path::Path;

use rstest::rstest;
use tempfile::TempDir;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};

use super::*;
use crate::trace::key::{TaskBasis, WeakKey};
use crate::trace::paths::{PathClass, RepoPath};
use crate::trace::probe::{AccessKind, Probe};

/// Writes `files` into a new directory.
fn write_repository(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let target = dir.path().join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text).unwrap();
    }
    dir
}

/// The identity of the task the scenarios finish.
fn build_identity() -> TraceIdentity {
    TraceIdentity {
        task: "app#check".parse::<TaskKey>().unwrap(),
        task_hash: None,
        weak_key: None,
        run: RunId(1),
        attempt: RunAttempt(1),
        shard: ShardName::from("s"),
    }
}

/// Records first sight of each of `files` as a read, and of `listed` as a
/// listing, as the recorder does.
fn see_first(dir: &Path, files: &[&str], listed: &[&str]) -> AccessLog {
    let mut log = AccessLog::default();
    for path in files {
        let meta = std::fs::symlink_metadata(dir.join(path)).unwrap();
        let probe = Probe::File(FileStamp::stamp_metadata(&meta));
        log.record_access(
            PathClass::Repository(RepoPath((*path).to_owned())),
            AccessKind::Observe,
            probe,
        );
    }
    for path in listed {
        let names = Probe::list_names(&dir.join(path));
        log.record_access(
            PathClass::Repository(RepoPath((*path).to_owned())),
            AccessKind::List,
            Probe::Directory(names),
        );
    }
    log
}

/// Rewrites the file with longer text.
fn edit_file(dir: &Path) {
    std::fs::write(dir.join("src/a.txt"), "edited, and longer\n").unwrap();
}

/// Deletes the file.
fn remove_file(dir: &Path) {
    std::fs::remove_file(dir.join("src/a.txt")).unwrap();
}

/// Adds a name to the directory.
fn add_file(dir: &Path) {
    std::fs::write(dir.join("src/new.txt"), "x").unwrap();
}

/// The hazard of the input at `path`.
fn changed(path: &str) -> Hazard {
    Hazard::InputChanged(path.to_owned())
}

#[rstest]
#[case::nothing_changes(|_: &Path| {}, &[])]
#[case::a_file_is_edited(edit_file, &[changed("src/a.txt")])]
#[case::a_file_is_removed(
    remove_file,
    &[changed("src"), changed("src/a.txt")],
)]
#[case::a_listed_directory_gains_a_name(add_file, &[changed("src")])]
fn a_changed_input_is_a_hazard(
    #[case] change: fn(&Path),
    #[case] wanted: &[Hazard],
) {
    let dir = write_repository(&[("src/a.txt", "one\n")]);
    let log = see_first(dir.path(), &["src/a.txt"], &["src"]);
    change(dir.path());
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert_eq!(recorded.hazards, wanted);
    assert_eq!(recorded.is_uploadable(), wanted.is_empty());
}

#[rstest]
#[case::an_empty_file("", "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391")]
#[case::a_line_of_text("hello\n", "ce013625030ba8dba906f756967f9e9ca394464a")]
fn a_read_file_carries_the_blob_id_git_gives_it(
    #[case] text: &str,
    #[case] blob: &str,
) {
    let dir = write_repository(&[("src/a.txt", text)]);
    let log = see_first(dir.path(), &["src/a.txt"], &[]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    let found: Vec<_> = recorded
        .trace
        .read_files()
        .map(|(path, id)| (path, id.to_string()))
        .collect();
    assert_eq!(found, vec![("src/a.txt", blob.to_owned())]);
    assert!(recorded.is_uploadable());
}

#[test]
fn a_symbolic_link_carries_the_blob_id_of_its_target_text() {
    let dir = write_repository(&[("src/a.txt", "x")]);
    std::os::unix::fs::symlink("a", dir.path().join("src/link")).unwrap();
    let log = see_first(dir.path(), &["src/link"], &[]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    let found: Vec<_> = recorded
        .trace
        .read_files()
        .map(|(_, id)| id.to_string())
        .collect();
    assert_eq!(
        found,
        vec!["2e65efe2a145dda7ee51d1741299f848e5bf752e".to_owned()]
    );
}

#[rstest]
#[case::a_failed_task(AccessLog::default(), false, &[Hazard::TaskFailed])]
#[case::a_call_that_could_not_be_read(
    AccessLog { unreadable: 2, ..AccessLog::default() },
    true,
    &[Hazard::Incomplete],
)]
fn a_failed_task_or_a_blind_spot_is_a_hazard(
    #[case] log: AccessLog,
    #[case] succeeded: bool,
    #[case] wanted: &[Hazard],
) {
    let dir = write_repository(&[]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, succeeded, build_identity());
    assert_eq!(recorded.hazards, wanted);
}

#[test]
fn a_task_the_summary_does_not_key_is_marked_unkeyed_and_one_it_keys_is_not() {
    let dir = write_repository(&[]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded =
        finisher.finish_trace(&AccessLog::default(), true, build_identity());
    let basis = TaskBasis {
        command: "vitest".to_owned(),
        definition: "{}".to_owned(),
    };
    let keyed = recorded.clone().complete_identity(None, Some(&basis));
    assert!(keyed.is_uploadable());
    assert_eq!(
        keyed.trace.identity.weak_key,
        Some(WeakKey::derive_weak_key(&basis))
    );
    let unkeyed = recorded.complete_identity(None, None);
    assert_eq!(unkeyed.hazards, vec![Hazard::Unkeyed]);
}

#[test]
fn a_written_path_counts_as_tracked_when_git_cannot_say() {
    let dir = write_repository(&[]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let log = AccessLog {
        written: ["out/a.txt".to_owned()].into(),
        ..AccessLog::default()
    };
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert_eq!(
        recorded.hazards,
        vec![Hazard::WroteTracked("out/a.txt".to_owned())]
    );
}

#[test]
fn a_task_that_ran_twice_is_marked_retried() {
    let dir = write_repository(&[]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded =
        finisher.finish_trace(&AccessLog::default(), true, build_identity());
    let task = recorded.trace.identity.task.clone();
    let once = recorded.clone().mark_retries(&[(task.clone(), 1)].into());
    let twice = recorded.mark_retries(&[(task, 2)].into());
    assert!(once.is_uploadable());
    assert_eq!(twice.hazards, vec![Hazard::TaskRetried]);
}

/// Makes `dir` a git repository.
fn init_repository(dir: &Path) {
    let status = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["init", "-q"])
        .status()
        .unwrap();
    assert!(status.success());
}

#[rstest]
#[case::an_ignored_directory_appears("coverage/x.json", &[])]
#[case::an_ignored_file_appears("run.log", &[])]
#[case::a_visible_name_appears("fresh.txt", &[changed("src")])]
fn a_listing_counts_only_names_git_does_not_ignore(
    #[case] created: &str,
    #[case] wanted: &[Hazard],
) {
    let dir = write_repository(&[
        (".gitignore", "coverage/\n*.log\n"),
        ("src/a.txt", "one\n"),
    ]);
    init_repository(dir.path());
    let log = see_first(dir.path(), &[], &["src"]);
    let target = dir.path().join("src").join(created);
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(target, "x").unwrap();
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert_eq!(recorded.hazards, wanted);
}

#[test]
fn a_stored_listing_leaves_out_ignored_names() {
    let dir = write_repository(&[
        (".gitignore", "coverage/\n"),
        ("src/a.txt", "one\n"),
        ("src/coverage/x", "x"),
    ]);
    init_repository(dir.path());
    let log = see_first(dir.path(), &[], &["src"]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    let listed: Vec<_> = recorded.trace.listed_directories().collect();
    assert_eq!(listed, vec![("src", vec!["a.txt"])]);
}
