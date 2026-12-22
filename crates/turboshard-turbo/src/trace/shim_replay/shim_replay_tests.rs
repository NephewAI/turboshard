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
#[case::a_lone_process("p /bin/node", 0)]
#[case::every_program_announces(
    "p /bin/sh\nx /bin/cat\np /bin/cat\nx /bin/ls\np /bin/ls",
    0
)]
#[case::a_program_that_never_announces("p /bin/sh\nx /bin/cat", 1)]
#[case::a_static_program_needs_no_announcement(
    "p /bin/sh\nx /bin/tool\nS /bin/tool",
    0
)]
#[case::a_failed_static_start_needs_none(
    "p /bin/sh\nx /bin/tool\nS /bin/tool\nF /bin/tool\nT /bin/tool",
    0
)]
#[case::a_failed_start_needs_no_announcement(
    "p /bin/sh\nx /bin/nope\nF /bin/nope",
    0
)]
#[case::a_task_with_no_shim_at_all("", 1)]
#[case::something_the_shim_could_not_see("p /bin/sh\nU /", 1)]
#[case::a_line_nobody_can_read("p /bin/sh\nnonsense", 1)]
#[case::a_package_in_pnpms_global_store(
    "p /bin/sh\no /h/store/v10/links/n/1/node_modules/n/i.js",
    1
)]
#[case::a_file_of_pnpms_content_store(
    "p /bin/sh\no /h/.local/share/pnpm/store/v10/files/00/abc",
    0
)]
#[case::a_path_that_is_not_text("p /bin/sh\no /a/\u{fffd}", 1)]
fn a_replay_counts_what_the_shim_could_not_see(
    #[case] text: &str,
    #[case] unseen: usize,
) {
    let lines: Vec<&str> = text.lines().collect();
    let (log, _repository) = replay_scene(&lines, later);
    assert_eq!(log.unseen, unseen);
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
            "p /bin/sh",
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
    let (log, repository) =
        replay_scene(&["p /bin/sh", "o $ROOT/src/a.txt"], begin);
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
    let (repository, logs) = write_scene(&["p /bin/sh", line]);
    let root = std::fs::canonicalize(repository.path()).unwrap();
    std::fs::create_dir_all(root.join("src/sub")).unwrap();
    std::fs::create_dir_all(root.join("node_modules")).unwrap();
    for (target, link) in [
        ("a.txt", "src/alias.txt"),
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
