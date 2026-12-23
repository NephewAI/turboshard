//! Scenarios of shim logs written by hand and replayed against real files.

use std::time::{Duration, SystemTime};

use rstest::rstest;

use super::*;
use crate::trace::paths::RepoPath;
use crate::trace::probe::FileStamp;

/// A minute after now.
fn later(now: SystemTime) -> SystemTime {
    now.checked_add(Duration::from_secs(60)).unwrap()
}

/// A minute before now.
fn earlier(now: SystemTime) -> SystemTime {
    now.checked_sub(Duration::from_secs(60)).unwrap()
}

/// A repository with `src/a.txt` and `src/b.txt` and the log lines written
/// for it; returns the repository and the log directory.
fn write_scene(lines: &[&str]) -> (tempfile::TempDir, tempfile::TempDir) {
    let repository = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(repository.path().join("src")).unwrap();
    for name in ["a.txt", "b.txt"] {
        std::fs::write(repository.path().join("src").join(name), "x").unwrap();
    }
    let logs = tempfile::tempdir().unwrap();
    let root = repository.path().to_string_lossy().into_owned();
    let text = lines
        .iter()
        .map(|line| line.replace("$ROOT", &root))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(logs.path().join("100.log"), text).unwrap();
    (repository, logs)
}

/// Replays `lines` for a task that started when `begin` says, given now.
fn replay_scene(
    lines: &[&str],
    begin: fn(SystemTime) -> SystemTime,
) -> (AccessLog, tempfile::TempDir) {
    let (repository, logs) = write_scene(lines);
    let root = std::fs::canonicalize(repository.path()).unwrap();
    let classifier = PathClassifier::new(&root.to_string_lossy());
    let started = begin(SystemTime::now());
    let log = ShimReplay {
        classifier: &classifier,
        started,
    }
    .replay_logs(logs.path());
    (log, repository)
}

#[rstest]
#[case::a_task_seen_to_its_end("c /\nx /bin/cat", 0)]
#[case::a_task_not_seen_to_its_end("x /bin/cat", 1)]
#[case::a_task_with_no_shim_at_all("", 1)]
#[case::a_line_nobody_can_read("c /\nnonsense", 1)]
#[case::a_path_that_is_not_text("c /\no /a/\u{fffd}", 1)]
fn a_replay_counts_what_the_shim_could_not_see(
    #[case] text: &str,
    #[case] unseen: usize,
) {
    let lines: Vec<&str> = text.lines().collect();
    let (log, _repository) = replay_scene(&lines, later);
    assert_eq!(log.unseen, unseen);
}

#[rstest]
#[case::a_package_of_the_global_store(
    "store/v11/links/n/1/node_modules/n",
    true
)]
#[case::the_content_store("store/v11/files/00/abc", false)]
#[case::pnpm_at_the_pinned_version(
    "package-manager-store/v11/links/@/pnpm/1/f2/node_modules/pnpm/pnpm",
    false
)]
fn what_pnpm_keeps_at_home_is_an_input_when_a_task_can_load_it(
    #[case] file: &str,
    #[case] is_input: bool,
) {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join(".local/share/pnpm").join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "").unwrap();
    let line = format!("x {}", path.display());
    let (log, _repository) = replay_scene(&["c /", &line], later);
    let expected = is_input.then(|| path.to_string_lossy().into_owned());
    let outside: Vec<&str> = log.outside.list_inputs().collect();
    assert_eq!(outside, Vec::from_iter(expected.as_deref()));
    assert_eq!(log.unseen, 0);
}

#[test]
fn a_link_out_of_the_repository_is_a_read_outside() {
    let (repository, logs) = write_scene(&["c /", "o $ROOT/src/out"]);
    let elsewhere = tempfile::NamedTempFile::new().unwrap();
    let link = repository.path().join("src/out");
    std::os::unix::fs::symlink(elsewhere.path(), link).unwrap();
    let root = repository.path().to_string_lossy();
    let log = ShimReplay {
        classifier: &PathClassifier::new(&root),
        started: later(SystemTime::now()),
    }
    .replay_logs(logs.path());
    let outside: Vec<&str> = log.outside.list_inputs().collect();
    assert_eq!(outside, [elsewhere.path().to_string_lossy()]);
}

#[test]
fn a_log_that_cannot_be_read_counts_as_unseen() {
    let (_repository, logs) = write_scene(&["c /"]);
    std::fs::create_dir(logs.path().join("200.log")).unwrap();
    let log = ShimReplay {
        classifier: &PathClassifier::new("/repo"),
        started: SystemTime::now(),
    }
    .replay_logs(logs.path());
    assert_eq!(log.unseen, 1);
}

#[test]
fn a_missing_log_directory_is_a_task_without_the_shim() {
    let classifier = PathClassifier::new("/repo");
    let log = ShimReplay {
        classifier: &classifier,
        started: SystemTime::now(),
    }
    .replay_logs(Path::new("/definitely/not/here"));
    assert_eq!(log.unseen, 1);
}

#[test]
fn a_replay_records_reads_probes_and_listings() {
    let (log, _repository) = replay_scene(
        &[
            "c /",
            "o $ROOT/src/a.txt",
            "s $ROOT/src/a.txt",
            "s $ROOT/src/missing.txt",
            "d $ROOT/src",
            "w $ROOT/out.txt",
        ],
        later,
    );
    let read: Vec<_> = log.files.keys().map(|path| path.0.as_str()).collect();
    assert_eq!(read, ["src/a.txt"]);
    assert!(log.absent.contains("src/missing.txt"));
    let listed: Vec<_> = log
        .listings
        .iter()
        .map(|(path, names)| (path.0.as_str(), names.clone()))
        .collect();
    assert_eq!(
        listed,
        [("src", vec!["a.txt".to_owned(), "b.txt".to_owned()])]
    );
    assert!(log.written.contains("out.txt"));
    assert_eq!(log.unseen, 0);
}

#[rstest]
#[case::made_before_the_task(later, false)]
#[case::changed_after_the_task_began(earlier, true)]
fn a_file_changed_since_the_task_began_is_stamped_as_changed(
    #[case] begin: fn(SystemTime) -> SystemTime,
    #[case] changed: bool,
) {
    let (log, repository) = replay_scene(&["c /", "o $ROOT/src/a.txt"], begin);
    let (path, stamp) = log.files.iter().next().unwrap();
    let real = std::fs::symlink_metadata(repository.path().join(path))
        .map(|meta| FileStamp::stamp_metadata(&meta))
        .unwrap();
    assert_eq!(*stamp != real, changed);
}

/// What the log holds of a path: a file, a listing, an absent path or a write.
fn holds_path(log: &AccessLog, path: &str) -> bool {
    let repo = RepoPath(path.to_owned());
    log.files.contains_key(&repo)
        || log.listings.contains_key(&repo)
        || log.absent.contains(path)
        || log.written.contains(path)
}

#[rstest]
#[case::a_linked_file("o $ROOT/src/alias.txt", "src/a.txt")]
#[case::below_a_linked_directory("o $ROOT/linked/b.txt", "src/b.txt")]
#[case::a_listing_of_a_linked_directory("d $ROOT/linked", "src")]
#[case::missing_below_a_link("s $ROOT/linked/none.txt", "src/none.txt")]
#[case::a_dangling_link("o $ROOT/src/dangling", "src/gone.txt")]
#[case::the_middle_of_two_links("o $ROOT/src/twice", "src/alias.txt")]
#[case::the_end_of_two_links("o $ROOT/src/twice", "src/a.txt")]
#[case::a_link_among_the_installed(
    "o $ROOT/node_modules/ui/b.txt",
    "src/b.txt"
)]
#[case::a_write_through_a_link("w $ROOT/src/alias.txt", "src/a.txt")]
#[case::up_from_a_linked_directory("o $ROOT/deep/../b.txt", "src/b.txt")]
fn a_touch_through_a_link_records_what_the_link_leads_to(
    #[case] line: &str,
    #[case] led_to: &str,
) {
    let (repository, logs) = write_scene(&["c /", line]);
    let root = std::fs::canonicalize(repository.path()).unwrap();
    std::fs::create_dir_all(root.join("src/sub")).unwrap();
    std::fs::create_dir_all(root.join("node_modules")).unwrap();
    for (target, link) in [
        ("a.txt", "src/alias.txt"),
        ("alias.txt", "src/twice"),
        ("src", "linked"),
        ("gone.txt", "src/dangling"),
        ("../src", "node_modules/ui"),
        ("src/sub", "deep"),
    ] {
        std::os::unix::fs::symlink(target, root.join(link)).unwrap();
    }
    let classifier = PathClassifier::new(&root.to_string_lossy());
    let log = ShimReplay {
        classifier: &classifier,
        started: later(SystemTime::now()),
    }
    .replay_logs(logs.path());
    assert!(holds_path(&log, led_to), "{log:?}");
}

#[rstest]
#[case::the_root_manifest("package.json", Some("{}"), true, false, false)]
#[case::a_root_manifest_that_is_not_there(
    "package.json",
    None,
    false,
    false,
    true
)]
#[case::a_root_manifest_that_does_not_parse(
    "package.json",
    Some("{"),
    false,
    true,
    false
)]
#[case::another_manifest("src/package.json", Some("{}"), false, true, false)]
fn the_script_runner_reads(
    #[case] path: &str,
    #[case] text: Option<&str>,
    #[case] by_runner: bool,
    #[case] by_task: bool,
    #[case] absent: bool,
) {
    let (repository, logs) = write_scene(&["c /", &format!("p $ROOT/{path}")]);
    if let Some(text) = text {
        std::fs::write(repository.path().join(path), text).unwrap();
    }
    let log = ShimReplay {
        classifier: &PathClassifier::new(&repository.path().to_string_lossy()),
        started: later(SystemTime::now()),
    }
    .replay_logs(logs.path());
    assert_eq!(log.runner.is_some(), by_runner);
    assert_eq!(log.files.contains_key(&RepoPath(path.to_owned())), by_task);
    assert_eq!(log.absent.contains(path), absent);
}
