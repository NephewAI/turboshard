//! Finishing a trace from an access log, against files on disk.

use std::path::Path;

use rstest::rstest;
use tempfile::TempDir;
use turboshard_plan::{RunAttempt, RunId, ShardName, ShortHash, TaskKey};

use super::*;
use crate::lib_tests::helpers::run_git;
use crate::trace::key::{TaskBasis, WeakKey};
use crate::trace::paths::{PathClass, RepoPath};
use crate::trace::probe::FileStamp;
use crate::trace::probe::{AccessKind, Probe};
use crate::trace::runner_manifest::{RunnerManifest, RunnerRead};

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
        portable_key: None,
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
        let class = PathClass::Repository(RepoPath((*path).to_owned()));
        let probe = Probe::probe_path(&dir.join(path), AccessKind::List);
        log.record_access(class, AccessKind::List, probe);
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
    AccessLog { unseen: 2, ..AccessLog::default() },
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
        definition: ShortHash::from("abcd1234"),
        global_inputs: ShortHash::from("g"),
        global: ShortHash::from("g"),
        external: None,
        env: std::collections::BTreeMap::new(),
    };
    let keyed = recorded.clone().complete_identity(None, Some(&basis));
    assert!(keyed.is_uploadable());
    assert_eq!(
        keyed.trace.identity.weak_key,
        Some(WeakKey::derive_weak_key(&basis))
    );
    assert_eq!(
        keyed.trace.identity.portable_key,
        Some(WeakKey::derive_portable_key(&basis))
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
    let once = recorded.clone().mark_retries(1);
    let twice = recorded.mark_retries(2);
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

#[rstest]
#[case::in_a_listing(AccessKind::List, &["src"], &[], &["src/coverage"])]
#[case::in_a_listing_and_gone_since(
    AccessKind::List,
    &["src"],
    &["src/coverage"],
    &["src/coverage"],
)]
#[case::beside_a_name_looked_up(AccessKind::LookUp, &["src"], &[], &[])]
#[case::beside_a_name_looked_up_and_gone_since(
    AccessKind::LookUp,
    &["src"],
    &["src/coverage"],
    &[],
)]
#[case::opened_by_a_look_up(
    AccessKind::LookUp,
    &["src", "src/coverage"],
    &[],
    &["src/coverage", "src/coverage/x.json"],
)]
fn an_ignored_directory_is_hidden_when_the_task_can_have_used_it(
    #[case] kind: AccessKind,
    #[case] seen: &[&str],
    #[case] gone: &[&str],
    #[case] hidden: &[&str],
) {
    let dir = write_repository(&[
        (".gitignore", "coverage/\n"),
        ("src/a.txt", "x"),
        ("src/coverage/x.json", "{}"),
    ]);
    init_repository(dir.path());
    let mut log = AccessLog::default();
    for path in seen {
        let class = PathClass::Repository(RepoPath((*path).to_owned()));
        let probe = Probe::probe_path(&dir.path().join(path), kind);
        log.record_access(class, kind, probe);
    }
    for path in gone {
        std::fs::remove_dir_all(dir.path().join(path)).unwrap();
    }
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let trace = finisher.finish_trace(&log, true, build_identity()).trace;
    assert_eq!(trace.hidden_paths().collect::<Vec<_>>(), hidden);
}

#[test]
fn what_git_tracks_replaces_the_names_of_a_look_up() {
    let dir = write_repository(&[("src/a.txt", "a"), ("src/sub/b.txt", "b")]);
    init_repository(dir.path());
    run_git(dir.path(), &["add", "-A"]);
    let mut log = AccessLog::default();
    let class = PathClass::Repository(RepoPath("src".to_owned()));
    let probe = Probe::probe_path(&dir.path().join("src"), AccessKind::LookUp);
    log.record_access(class.clone(), AccessKind::LookUp, probe);
    log.record_access(class, AccessKind::ListTracked, Probe::Unknown);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let trace = finisher.finish_trace(&log, true, build_identity()).trace;
    let listed: Vec<_> = trace.listed_directories().collect();
    assert_eq!(
        listed,
        vec![("src", vec!["a.txt", "sub"]), ("src/sub", vec!["b.txt"])]
    );
}

#[rstest]
#[case::an_ignored_file_is_deleted(
    &["coverage/.tmp/part.json"], &[], "coverage", &[],
)]
#[case::an_ignored_directory_is_deleted(
    &[], &["coverage/.tmp"], "coverage", &[],
)]
#[case::a_visible_file_is_deleted(
    &["fresh/part.json"], &[], "fresh", &[changed("fresh/part.json")],
)]
#[case::a_visible_directory_is_deleted(
    &[], &["fresh/dir"], "fresh", &[changed("fresh/dir")],
)]
fn an_ignored_path_that_changes_is_not_a_hazard(
    #[case] files: &[&str],
    #[case] listed: &[&str],
    #[case] removed: &str,
    #[case] wanted: &[Hazard],
) {
    let dir = write_repository(&[
        (".gitignore", "coverage/\n"),
        ("coverage/.tmp/part.json", "{}"),
        ("fresh/part.json", "{}"),
        ("fresh/dir/x", "x"),
    ]);
    init_repository(dir.path());
    let log = see_first(dir.path(), files, listed);
    std::fs::remove_dir_all(dir.path().join(removed)).unwrap();
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert_eq!(recorded.hazards, wanted);
    assert!(
        recorded
            .trace
            .listed_directories()
            .all(|(d, _)| d != "coverage/.tmp")
    );
}

#[rstest]
#[case::missing_at_first_sight(true, -3600, false, true)]
#[case::born_after_the_start(false, -3600, false, true)]
#[case::there_before_the_start(false, 3600, false, false)]
#[case::created_but_tracked(true, -3600, true, false)]
fn a_listing_of_a_directory_the_task_made_is_not_an_input(
    #[case] absent: bool,
    #[case] start_offset: i64,
    #[case] tracked: bool,
    #[case] dropped: bool,
) {
    let dir = write_repository(&[("work/seen.txt", "x")]);
    init_repository(dir.path());
    if tracked {
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["add", "work/seen.txt"])
            .status()
            .unwrap();
        assert!(status.success());
    }
    let mut log = see_first(dir.path(), &[], &["work"]);
    log.started = Some(shift_now(start_offset));
    if absent {
        log.absent.insert("work".to_owned());
    }
    add_new_name(dir.path());
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    let listed = recorded.trace.listed_directories().count();
    assert_eq!(listed == 0, dropped);
    assert_eq!(recorded.hazards.is_empty(), dropped);
}

/// Adds a name to `work`.
fn add_new_name(dir: &Path) {
    std::fs::write(dir.join("work/new.txt"), "x").unwrap();
}

#[rstest]
#[case::made_by_the_task(-3600, false, false)]
#[case::there_before_the_start(3600, false, true)]
#[case::made_but_tracked(-3600, true, true)]
fn an_untracked_file_the_task_made_is_not_an_input(
    #[case] start_offset: i64,
    #[case] tracked: bool,
    #[case] kept: bool,
) {
    let dir = write_repository(&[("work/version.txt", "1\n")]);
    init_repository(dir.path());
    if tracked {
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["add", "work/version.txt"])
            .status()
            .unwrap();
        assert!(status.success());
    }
    let mut log = see_first(dir.path(), &["work/version.txt"], &[]);
    log.started = Some(shift_now(start_offset));
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert_eq!(recorded.trace.read_files().count() == 1, kept);
}

#[test]
fn a_stored_listing_of_the_root_leaves_out_the_git_directory_and_ignored_names()
{
    let dir = write_repository(&[
        (".gitignore", "coverage/\n"),
        ("a.txt", "one\n"),
        ("coverage/x", "x"),
    ]);
    init_repository(dir.path());
    let log = see_first(dir.path(), &[], &[""]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert!(recorded.hazards.is_empty(), "{:?}", recorded.hazards);
    let listed: Vec<_> = recorded.trace.listed_directories().collect();
    assert_eq!(listed, vec![("", vec![".gitignore", "a.txt"])]);
}

/// The time `seconds` from now, before it when negative.
fn shift_now(seconds: i64) -> std::time::SystemTime {
    let now = std::time::SystemTime::now();
    let shift = std::time::Duration::from_secs(seconds.unsigned_abs());
    if seconds < 0 {
        now.checked_sub(shift).unwrap()
    } else {
        now.checked_add(shift).unwrap()
    }
}

#[test]
fn a_tracked_file_under_an_ignore_rule_is_still_a_tracked_read() {
    let dir = write_repository(&[
        (".gitignore", "out/\n"),
        ("out/kept.txt", "kept\n"),
        ("out/dropped.txt", "dropped\n"),
    ]);
    let git = |args: &[&str]| {
        let done = std::process::Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(args)
            .status()
            .unwrap();
        assert!(done.success());
    };
    git(&["init", "-q"]);
    git(&["add", "-f", "out/kept.txt"]);
    let log =
        see_first(dir.path(), &["out/kept.txt", "out/dropped.txt"], &["out"]);
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    let read: Vec<_> = recorded.trace.read_files().map(|(p, _)| p).collect();
    assert!(read.contains(&"out/kept.txt"), "{read:?}");
    assert_eq!(recorded.hazards, Vec::<Hazard>::new());
}

#[test]
fn a_listing_of_tracked_files_that_git_cannot_repeat_is_a_blind_spot() {
    let dir = write_repository(&[("src/a.txt", "one\n")]);
    let log = AccessLog {
        indexed: [RepoPath(String::new())].into(),
        ..AccessLog::default()
    };
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert_eq!(recorded.hazards, [Hazard::Incomplete]);
}

#[rstest]
#[case::left_alone("{}", &[])]
#[case::edited("{\"name\":\"root\"}", &[changed("package.json")])]
fn a_manifest_that_changes_after_the_runner_read_it_is_a_hazard(
    #[case] text: &str,
    #[case] wanted: &[Hazard],
) {
    let dir = write_repository(&[("package.json", "{}")]);
    let path = dir.path().join("package.json");
    let minute = std::time::Duration::from_secs(60);
    let began = std::time::SystemTime::now().checked_add(minute).unwrap();
    let log = AccessLog {
        runner: RunnerRead::read_manifest(&path, began),
        ..AccessLog::default()
    };
    if text != "{}" {
        std::fs::write(&path, text).unwrap();
    }
    let finisher = TraceFinisher::new(dir.path().to_path_buf());
    let recorded = finisher.finish_trace(&log, true, build_identity());
    assert_eq!(recorded.hazards, wanted);
    assert_eq!(
        recorded.trace.runner_manifest,
        RunnerManifest::parse_manifest("{}")
    );
}
