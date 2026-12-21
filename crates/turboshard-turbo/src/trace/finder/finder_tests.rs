//! Judging stored traces against a real git checkout and a real lockfile.

use std::path::Path;
use std::process::Command;

use std::collections::BTreeMap;

use rstest::rstest;
use turboshard_plan::{
    AffectedScope, ListingStatus, PackageName, ReportCount, RunAttempt, RunId,
    ScriptPresence, ShardName, ShortHash, TaskHash, TaskHashParts, TaskIndex,
    TaskKey, TaskName, TurboTask,
};

use super::*;
use crate::trace::blob::BlobId;
use crate::trace::format::{
    FileRead, PathIndex, Trace, TraceIdentity, TraceVersion,
};
use crate::trace::head::GitHead;
use crate::trace::key::{TaskBasis, WeakKey};
use crate::trace::miss::MissKind;
use crate::trace::resolution::{PackageResolution, PackageVersion};
use crate::trace::stored::{StoredBundle, StoredTrace};
use crate::trace::wanted::{TraceCandidates, TraceWanted};

/// A lockfile where `ui` installs `is-odd` at the given version, and the root
/// installs `ms` for every package, as it does test tools.
fn write_lockfile(odd: &str, left_pad: &str) -> String {
    format!(
        r"lockfileVersion: '9.0'
importers:
  .:
    devDependencies:
      ms: {{specifier: 2.1.3, version: 2.1.3}}
  apps/web:
    dependencies:
      left-pad: {{specifier: ^1.3.0, version: {left_pad}}}
  libs/ui:
    dependencies:
      is-odd: {{specifier: ^3.0.0, version: {odd}}}
packages:
  left-pad@1.3.0: {{resolution: {{integrity: sha512-aaa}}}}
  left-pad@1.3.1: {{resolution: {{integrity: sha512-aab}}}}
  is-odd@3.0.1: {{resolution: {{integrity: sha512-bbb}}}}
  is-odd@3.0.2: {{resolution: {{integrity: sha512-ccc}}}}
  ms@2.1.3: {{resolution: {{integrity: sha512-ddd}}}}
snapshots:
  left-pad@1.3.0: {{}}
  left-pad@1.3.1: {{}}
  is-odd@3.0.1: {{}}
  is-odd@3.0.2: {{}}
  ms@2.1.3: {{}}
"
    )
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

/// Writes the files of the commit and stages them.
fn write_commit(dir: &Path, odd: &str, left_pad: &str, source: &str) {
    let files = [
        ("pnpm-lock.yaml", write_lockfile(odd, left_pad)),
        (
            "package.json",
            r#"{"devDependencies":{"ms":"2.1.3"}}"#.to_owned(),
        ),
        (
            "apps/web/package.json",
            r#"{"name":"web","dependencies":{"left-pad":"^1.3.0"}}"#.to_owned(),
        ),
        (
            "libs/ui/package.json",
            r#"{"name":"ui","dependencies":{"is-odd":"^3.0.0"}}"#.to_owned(),
        ),
        ("apps/web/src/a.ts", source.to_owned()),
    ];
    for (path, text) in files {
        let target = dir.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text).unwrap();
    }
    run_git(dir, &["add", "-A"]);
}

/// The key of the task the scenarios judge.
fn key() -> TaskKey {
    TaskKey {
        package: PackageName::from("web"),
        task: TaskName::from("test"),
    }
}

/// The task, hashed as `hash` and defined as `definition`.
fn build_task(hash: &str, definition: &str) -> TurboTask {
    TurboTask {
        hash: Some(TaskHash::from(hash)),
        parts: Some(TaskHashParts {
            global: ShortHash::from("g"),
            external: None,
            definition: ShortHash::from(definition),
            env: BTreeMap::new(),
        }),
        hash_reason: None,
        deps: Vec::<TaskIndex>::new(),
        tags: Vec::new(),
        package_tags: Vec::new(),
        cacheable: CachePolicy::Cached,
        script: ScriptPresence::Present,
        listing: ListingStatus::Listed,
        scope: AffectedScope::Affected,
        pass_through_env: Vec::new(),
    }
}

/// The packages of the checkout: `web` depends on `ui`.
fn build_layout() -> WorkspaceLayout {
    WorkspaceLayout {
        dirs: [
            (PackageName::from("web"), "apps/web".to_owned()),
            (PackageName::from("ui"), "libs/ui".to_owned()),
        ]
        .into(),
        deps: [(PackageName::from("web"), vec![PackageName::from("ui")])]
            .into(),
        reads: BTreeMap::new(),
    }
}

fn resolve(name: &str, version: &str) -> PackageResolution {
    PackageResolution {
        name: name.to_owned(),
        version: PackageVersion(version.to_owned()),
    }
}

/// A trace of the task that read `src/a.ts` as `source` and loaded `is-odd`
/// and the root's `ms`.
fn record_trace(source: &str, run: u64, definition: &str, hash: &str) -> Trace {
    let basis = TaskBasis {
        definition: ShortHash::from(definition),
    };
    Trace {
        version: TraceVersion::One,
        identity: TraceIdentity {
            task: key(),
            task_hash: Some(TaskHash::from(hash)),
            weak_key: Some(WeakKey::derive_weak_key(&basis)),
            run: RunId(run),
            attempt: RunAttempt(1),
            shard: ShardName::from("s"),
        },
        paths: vec!["apps/web/src/a.ts".to_owned()],
        reads: vec![FileRead(
            PathIndex::at_position(0),
            BlobId::hash_bytes(source.as_bytes()),
        )],
        listings: Vec::new(),
        absent: Vec::new(),
        executables: Vec::new(),
        resolutions: vec![resolve("is-odd", "3.0.1"), resolve("ms", "2.1.3")],
        outside: Vec::new(),
        manifests: Vec::new(),
        whole_listings: Vec::new(),
    }
}

/// Judges the task at the checkout in `dir` against `candidates`.
fn judge(dir: &Path, hit: bool, candidates: &[Trace]) -> TraceFindings {
    let traces = candidates
        .iter()
        .map(|trace| StoredTrace::store_trace(trace).unwrap())
        .collect();
    judge_stored(dir, hit, StoredBundle { traces })
}

/// Judges the task at the checkout in `dir` against the stored `bundle`.
fn judge_stored(dir: &Path, hit: bool, bundle: StoredBundle) -> TraceFindings {
    let head = GitHead::read_index(dir).unwrap();
    let layout = build_layout();
    let tasks = TaskList::new(vec![(key(), build_task("now", "d1"))]).unwrap();
    let missed: BTreeSet<TaskKey> =
        if hit { BTreeSet::new() } else { [key()].into() };
    let wanted = TraceWanted::list_wanted(&tasks, &missed);
    let kept = TraceCandidates::default().keep_wanted(bundle, &wanted);
    TraceFinder::open_finder(&head, &layout).find_traces(&tasks, &missed, &kept)
}

/// Sets up a checkout at `before`, records the trace there, moves the checkout
/// to `after` and judges.
fn judge_change(
    before: (&str, &str, &str),
    after: (&str, &str, &str),
) -> TraceFindings {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), before.0, before.1, before.2);
    let trace = record_trace(before.2, 1, "d1", "old");
    write_commit(dir.path(), after.0, after.1, after.2);
    judge(dir.path(), false, &[trace])
}

#[rstest]
#[case::nothing_changed(("3.0.1", "1.3.0", "x"), ("3.0.1", "1.3.0", "x"), None)]
#[case::a_read_file_was_edited(
    ("3.0.1", "1.3.0", "x"),
    ("3.0.1", "1.3.0", "y"),
    Some(MissKind::FileChanged),
)]
#[case::a_loaded_package_was_bumped_in_the_closure(
    ("3.0.1", "1.3.0", "x"),
    ("3.0.2", "1.3.0", "x"),
    Some(MissKind::Lockfile),
)]
#[case::a_package_outside_the_closure_was_bumped(
    ("3.0.1", "1.3.0", "x"),
    ("3.0.1", "1.3.1", "x"),
    None,
)]
fn a_trace_holds_until_what_it_read_or_loaded_changes(
    #[case] before: (&str, &str, &str),
    #[case] after: (&str, &str, &str),
    #[case] wanted: Option<MissKind>,
) {
    let found = judge_change(before, after);
    assert_eq!(found.matched.contains_key(&key()), wanted.is_none());
    assert_eq!(found.missed.get(&key()).map(|miss| miss.kind), wanted);
}

#[test]
fn the_newest_trace_that_holds_is_the_one_found() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let stale = record_trace("other", 9, "d1", "a");
    let good = record_trace("x", 8, "d1", "b");
    let found = judge(dir.path(), false, &[stale, good.clone()]);
    assert_eq!(found.matched.get(&key()), Some(&good));
}

#[test]
fn a_trace_of_another_definition_is_no_candidate() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let other = record_trace("x", 8, "d2", "b");
    let found = judge(dir.path(), false, &[other]);
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        Some(MissKind::NoCandidate)
    );
    assert_eq!(
        found.count_misses().get(&MissKind::NoCandidate),
        Some(&ReportCount(1))
    );
    assert_eq!(found.count_considered(), ReportCount(1));
}

#[rstest]
#[case::the_hash_it_was_recorded_at("now", 1)]
#[case::another_hash("older", 0)]
fn a_cache_hit_keeps_the_trace_recorded_at_its_hash(
    #[case] recorded_at: &str,
    #[case] kept: usize,
) {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let trace = record_trace("x", 8, "d1", recorded_at);
    let found = judge(dir.path(), true, &[trace]);
    assert_eq!(found.refreshed.len(), kept);
    assert!(found.matched.is_empty() && found.missed.is_empty());
}

#[test]
fn a_checkout_without_a_lockfile_matches_only_tasks_that_loaded_nothing() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    run_git(dir.path(), &["rm", "-q", "--cached", "pnpm-lock.yaml"]);
    let loaded = record_trace("x", 8, "d1", "b");
    let found = judge(dir.path(), false, std::slice::from_ref(&loaded));
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        Some(MissKind::Lockfile)
    );
    let bare = Trace {
        resolutions: Vec::new(),
        ..loaded
    };
    let found = judge(dir.path(), false, &[bare]);
    assert!(found.matched.contains_key(&key()));
}

#[test]
fn a_candidate_that_does_not_decode_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let good = record_trace("x", 8, "d1", "b");
    let mut broken =
        serde_json::to_value(record_trace("x", 9, "d1", "b")).unwrap();
    broken["paths"] = "not a path table".into();
    let broken: StoredTrace = serde_json::from_value(broken).unwrap();
    let stored = StoredTrace::store_trace(&good).unwrap();
    let found = judge_stored(
        dir.path(),
        false,
        StoredBundle {
            traces: vec![broken.clone(), stored],
        },
    );
    assert_eq!(found.matched.get(&key()), Some(&good));
    let found = judge_stored(
        dir.path(),
        false,
        StoredBundle {
            traces: vec![broken],
        },
    );
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        Some(MissKind::NoCandidate)
    );
}
