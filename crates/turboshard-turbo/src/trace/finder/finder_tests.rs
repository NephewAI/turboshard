//! Judging stored traces against a real git checkout and a real lockfile.

use std::path::Path;
use std::process::Command;

use std::collections::{BTreeMap, BTreeSet};

use rstest::rstest;
use turboshard_plan::{
    AffectedScope, CachePolicy, ListingStatus, PackageName, ReportCount,
    RunAttempt, RunId, ScriptPresence, ShardName, ShortHash, TaskHash,
    TaskHashParts, TaskIndex, TaskKey, TaskName, TurboTask,
};

use super::*;
use crate::lib_tests::helpers::{capture_logs, read_log_lines};
use crate::trace::blob::BlobId;
use crate::trace::format::{
    FileRead, PathIndex, Trace, TraceIdentity, TraceVersion,
};
use crate::trace::head::GitHead;
use crate::trace::judging::TraceJudging;
use crate::trace::key::{TaskBasis, WeakKey};
use crate::trace::link_read::{LinkBase, LinkRead};
use crate::trace::miss::{MissKind, TraceMiss};
use crate::trace::stored::{StoredBundle, StoredTrace};
use turboshard_plan::{TaskList, WorkspaceLayout};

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
            global_inputs: ShortHash::from("g"),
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
        outputs: Vec::new(),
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

/// The link through which `ui` loads `is-odd` at `version`.
fn link_odd(version: &str) -> LinkRead {
    LinkRead {
        from: LinkBase::Importer("libs/ui".to_owned()),
        name: "is-odd".to_owned(),
        answer: Some(format!("is-odd={version}")),
    }
}

/// The identity of the task in run `run`, defined as `definition` and hashed as
/// `hash`.
fn build_identity(run: u64, definition: &str, hash: &str) -> TraceIdentity {
    let basis = TaskBasis {
        definition: ShortHash::from(definition),
        global_inputs: ShortHash::from("g"),
        global: ShortHash::from("g"),
        external: None,
        env: BTreeMap::new(),
    };
    TraceIdentity {
        task: key(),
        task_hash: Some(TaskHash::from(hash)),
        weak_key: Some(WeakKey::derive_weak_key(&basis)),
        portable_key: None,
        run: RunId(run),
        attempt: RunAttempt(1),
        shard: ShardName::from("s"),
    }
}

/// A trace of the task that read `src/a.ts` as `source` and loaded `is-odd`.
fn record_trace(source: &str, run: u64, definition: &str, hash: &str) -> Trace {
    Trace {
        version: TraceVersion::Four,
        identity: build_identity(run, definition, hash),
        paths: vec!["apps/web/src/a.ts".to_owned()],
        reads: vec![FileRead(
            PathIndex::at_position(0),
            BlobId::hash_bytes(source.as_bytes()),
        )],
        listings: Vec::new(),
        searched: Vec::new(),
        absent: Vec::new(),
        hidden: Vec::new(),
        links: vec![link_odd("3.0.1")],
        runner_manifest: None,
        executables: Vec::new(),
    }
}

/// Stores each of `traces`.
fn store_all(traces: &[Trace]) -> StoredBundle {
    StoredBundle {
        traces: traces
            .iter()
            .map(|trace| StoredTrace::store_trace(trace).unwrap())
            .collect(),
    }
}

/// Judges the task at the checkout in `dir` against `candidates`, in one
/// bundle.
fn judge(dir: &Path, hit: bool, candidates: &[Trace]) -> TraceFindings {
    judge_stored(dir, hit, vec![store_all(candidates)])
}

/// Judges the task at the checkout in `dir` against the stored `bundles`,
/// newest first.
fn judge_stored(
    dir: &Path,
    hit: bool,
    bundles: Vec<StoredBundle>,
) -> TraceFindings {
    let head = GitHead::read_index(dir).unwrap();
    let tasks = TaskList::new(vec![(key(), build_task("now", "d1"))]).unwrap();
    let missed: BTreeSet<TaskKey> =
        if hit { BTreeSet::new() } else { [key()].into() };
    let judging =
        TraceJudging::list_judging(Some(head), build_layout(), &tasks, &missed);
    bundles
        .into_iter()
        .fold(TraceFinder::open_finder(&judging), |found, bundle| {
            found.find_in_bundle(bundle)
        })
        .finish_findings()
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
#[case::a_loaded_package_was_bumped(
    ("3.0.1", "1.3.0", "x"),
    ("3.0.2", "1.3.0", "x"),
    Some(MissKind::Lockfile),
)]
#[case::a_package_it_did_not_load_was_bumped(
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
    assert_eq!(held_trace(&found), Some(good));
}

#[test]
fn a_trace_of_another_definition_is_no_candidate() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let other = record_trace("x", 8, "d2", "b");
    let found = judge(dir.path(), false, &[other]);
    assert_eq!(
        found.missed.get(&key()),
        Some(&TraceMiss::about(MissKind::NoCandidate, &key().task.0))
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
        links: Vec::new(),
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
        vec![StoredBundle {
            traces: vec![broken.clone(), stored],
        }],
    );
    assert_eq!(held_trace(&found), Some(good));
    let found = judge_stored(
        dir.path(),
        false,
        vec![StoredBundle {
            traces: vec![broken],
        }],
    );
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        Some(MissKind::Undecodable)
    );
}

/// The decoded trace the findings hold for the task.
fn held_trace(found: &TraceFindings) -> Option<Trace> {
    found
        .matched
        .get(&key())
        .map(|stored| stored.decode_stored().unwrap())
}

/// A commit where `src/a.ts` holds `x`, and the bundles of runs that recorded
/// `a.ts` as each of `sources`, newest first, one run per bundle.
fn judge_runs(sources: &[&str]) -> (TraceFindings, Vec<Trace>) {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let traces: Vec<Trace> = sources
        .iter()
        .zip(1_u64..)
        .map(|(source, run)| record_trace(source, run, "d1", "b"))
        .collect();
    let bundles = traces
        .iter()
        .map(|trace| store_all(std::slice::from_ref(trace)))
        .collect();
    (judge_stored(dir.path(), false, bundles), traces)
}

#[rstest]
#[case::the_newest_holding_run_wins(&["y", "x", "x"], Some(1))]
#[case::a_run_that_holds_beats_the_newer_miss(&["y", "y", "x"], Some(2))]
#[case::the_first_run_holds(&["x", "y"], Some(0))]
#[case::no_run_holds(&["y", "z"], None)]
fn the_first_run_that_holds_is_found_whichever_runs_follow(
    #[case] sources: &[&str],
    #[case] wanted: Option<usize>,
) {
    let (found, traces) = judge_runs(sources);
    assert_eq!(
        held_trace(&found),
        wanted.map(|at| traces.get(at).unwrap().clone())
    );
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        wanted.is_none().then_some(MissKind::FileChanged)
    );
}

#[test]
fn the_miss_reported_is_the_first_candidates() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let newest = Trace {
        links: vec![link_odd("9.9.9")],
        ..record_trace("x", 9, "d1", "b")
    };
    let older = record_trace("y", 8, "d1", "b");
    let found = judge(dir.path(), false, &[newest, older]);
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        Some(MissKind::Lockfile)
    );
}

/// A stored trace of the task that does not decode, distinct by `run`.
fn break_trace(run: u64) -> StoredTrace {
    let mut broken =
        serde_json::to_value(record_trace("x", run, "d1", "b")).unwrap();
    broken["paths"] = "not a path table".into();
    serde_json::from_value(broken).unwrap()
}

/// How many lines about a trace that does not decode the logs hold.
fn count_decode_failures() -> usize {
    read_log_lines()
        .iter()
        .filter(|line| line.contains("undecodable"))
        .count()
}

#[test]
fn a_candidate_after_the_one_that_holds_is_never_decoded() {
    capture_logs();
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let good = record_trace("x", 8, "d1", "b");
    let found = judge_stored(
        dir.path(),
        false,
        vec![
            store_all(std::slice::from_ref(&good)),
            StoredBundle {
                traces: vec![break_trace(7)],
            },
        ],
    );
    assert_eq!(held_trace(&found), Some(good));
    assert_eq!(count_decode_failures(), 0);
}

#[test]
fn identical_candidates_are_judged_once() {
    capture_logs();
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let broken = break_trace(7);
    let found = judge_stored(
        dir.path(),
        false,
        vec![
            StoredBundle {
                traces: vec![broken.clone(), broken.clone()],
            },
            StoredBundle {
                traces: vec![broken],
            },
        ],
    );
    assert_eq!(count_decode_failures(), 1);
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        Some(MissKind::Undecodable)
    );
}

#[test]
fn a_commit_git_cannot_read_matches_nothing() {
    let tasks = TaskList::new(vec![(key(), build_task("now", "d1"))]).unwrap();
    let judging = TraceJudging::<GitHead>::list_judging(
        None,
        build_layout(),
        &tasks,
        &[key()].into(),
    );
    let found = TraceFinder::open_finder(&judging)
        .find_in_bundle(store_all(&[record_trace("x", 8, "d1", "b")]))
        .finish_findings();
    assert_eq!(
        found.missed.get(&key()).map(|miss| miss.kind),
        Some(MissKind::NoCandidate)
    );
}

#[test]
fn settled_tasks_are_counted() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    let head = GitHead::read_index(dir.path()).unwrap();
    let tasks = TaskList::new(vec![(key(), build_task("now", "d1"))]).unwrap();
    let judging = TraceJudging::list_judging(
        Some(head),
        build_layout(),
        &tasks,
        &[key()].into(),
    );
    let open = TraceFinder::open_finder(&judging)
        .find_in_bundle(store_all(&[record_trace("y", 7, "d1", "b")]));
    assert_eq!(open.count_settled(), ReportCount(0));
    assert!(open.count_read_bytes().0 > 0);
    let settled =
        open.find_in_bundle(store_all(&[record_trace("x", 8, "d1", "b")]));
    assert_eq!(settled.count_settled(), ReportCount(1));
}

#[test]
fn a_default_judging_leaves_every_task_without_a_candidate() {
    let judging = TraceJudging::<GitHead>::default();
    let found = TraceFinder::open_finder(&judging).finish_findings();
    assert!(found.matched.is_empty() && found.missed.is_empty());
}

/// A trace that also found each of `absent` missing.
fn record_absent(absent: &[&str], source: &str, run: u64) -> Trace {
    let mut trace = record_trace(source, run, "d1", "b");
    for path in absent {
        let at = PathIndex::at_position(trace.paths.len());
        trace.paths.push((*path).to_owned());
        trace.absent.push(at);
    }
    trace
}

/// Judges `candidates`, newest first, at a commit where `src/a.ts` holds `x`.
fn judge_fixed(candidates: &[Trace]) -> TraceFindings {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    write_commit(dir.path(), "3.0.1", "1.3.0", "x");
    judge(dir.path(), false, candidates)
}

#[rstest]
#[case::an_edited_file(
    &[record_absent(&[], "y", 9)],
    Some((9, &["apps/web/src/a.ts"][..]))
)]
#[case::the_candidate_with_the_fewest_changes(
    &[
        record_absent(&["libs/ui/package.json"], "y", 9),
        record_absent(&["libs/ui/package.json"], "x", 8),
    ],
    Some((8, &["libs/ui/package.json"][..]))
)]
#[case::the_newest_of_two_with_as_many(
    &[
        record_absent(&["libs/ui/package.json"], "x", 9),
        record_absent(&[], "y", 8),
    ],
    Some((9, &["libs/ui/package.json"][..]))
)]
#[case::a_package_that_changed_too(
    &[Trace {
        links: vec![link_odd("9.9.9")],
        ..record_absent(&[], "y", 9)
    }],
    None
)]
#[case::a_candidate_that_holds(
    &[record_absent(&[], "y", 9), record_absent(&[], "x", 8)],
    None
)]
fn a_missed_task_keeps_the_trace_that_the_fewest_changed_files_stop(
    #[case] candidates: &[Trace],
    #[case] wanted: Option<(u64, &[&str])>,
) {
    let found = judge_fixed(candidates);
    let kept = found.changed.get(&key()).map(|kept| {
        let changed = kept.changed.iter().map(String::as_str);
        (kept.trace.identity().run.0, changed.collect::<Vec<_>>())
    });
    assert_eq!(kept, wanted.map(|(run, paths)| (run, paths.to_vec())));
}

#[rstest]
#[case::the_task(key(), true)]
#[case::another_task("ui#test".parse().unwrap(), false)]
fn an_unaffected_task_holds_with_its_own_trace(
    #[case] unaffected: TaskKey,
    #[case] holds: bool,
) {
    let changed = record_absent(&[], "y", 9);
    let found = judge_fixed(std::slice::from_ref(&changed))
        .accept_unaffected(&[unaffected].into());
    assert_eq!(held_trace(&found), holds.then_some(changed));
    assert_eq!(found.missed.contains_key(&key()), !holds);
    assert_eq!(found.changed.contains_key(&key()), !holds);
}
