//! Which stored traces the plan keeps.

use std::collections::BTreeMap;

use rstest::rstest;
use turboshard_plan::{
    AffectedScope, ListingStatus, RunAttempt, RunId, ScriptPresence, ShardName,
    ShortHash, TaskHashParts, TurboTask,
};

use super::*;
use crate::trace::format::{Trace, TraceIdentity, TraceVersion};

/// The task every scenario is about.
fn key() -> TaskKey {
    "app#check".parse().unwrap()
}

/// The weak key of tasks defined as `definition`.
fn weak(definition: &str) -> WeakKey {
    WeakKey::derive_weak_key(&TaskBasis {
        definition: ShortHash::from(definition),
    })
}

/// A cacheable task hashed as `hash` and defined as `definition`.
fn build_task(
    hash: Option<&str>,
    definition: Option<&str>,
    cacheable: CachePolicy,
) -> TurboTask {
    TurboTask {
        hash: hash.map(TaskHash::from),
        parts: definition.map(|definition| TaskHashParts {
            global: ShortHash::from("g"),
            external: None,
            definition: ShortHash::from(definition),
            env: BTreeMap::new(),
        }),
        hash_reason: None,
        deps: Vec::new(),
        tags: Vec::new(),
        package_tags: Vec::new(),
        cacheable,
        script: ScriptPresence::Present,
        listing: ListingStatus::Listed,
        scope: AffectedScope::Affected,
        pass_through_env: Vec::new(),
    }
}

/// A stored trace of `task` that run `run` recorded at `hash` under the weak
/// key of `definition`.
fn build_stored(
    task: &str,
    run: u64,
    hash: Option<&str>,
    definition: &str,
) -> StoredTrace {
    let trace = Trace {
        version: TraceVersion::One,
        identity: TraceIdentity {
            task: task.parse().unwrap(),
            task_hash: hash.map(TaskHash::from),
            weak_key: Some(weak(definition)),
            run: RunId(run),
            attempt: RunAttempt(1),
            shard: ShardName::from("s"),
        },
        paths: Vec::new(),
        reads: Vec::new(),
        listings: Vec::new(),
        absent: Vec::new(),
        executables: Vec::new(),
        resolutions: Vec::new(),
        outside: Vec::new(),
        manifests: Vec::new(),
        whole_listings: Vec::new(),
    };
    StoredTrace::store_trace(&trace).unwrap()
}

/// Offers `offered`, newest first, as two bundles to a plan that needs the
/// traces of the one task `task`, and lists the runs kept.
fn keep_runs(
    task: TurboTask,
    missed: bool,
    offered: &[StoredTrace],
) -> Vec<u64> {
    let tasks = TaskList::new(vec![(key(), task)]).unwrap();
    let missing = if missed {
        BTreeSet::from([key()])
    } else {
        BTreeSet::new()
    };
    let wanted = TraceWanted::list_wanted(&tasks, &missing);
    let (first, second) = offered.split_at(offered.len().min(1));
    let bundles = [first, second].map(|traces| StoredBundle {
        traces: traces.to_vec(),
    });
    let kept = bundles
        .into_iter()
        .fold(TraceCandidates::default(), |kept, bundle| {
            kept.keep_wanted(bundle, &wanted)
        });
    kept.list_task_candidates(&key())
        .iter()
        .map(|trace| trace.identity().run.0)
        .collect()
}

#[rstest]
#[case::a_missed_task_keeps_every_candidate_newest_first(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    true,
    vec![
        build_stored("app#check", 9, Some("h"), "d1"),
        build_stored("app#check", 8, Some("old"), "d1"),
        build_stored("app#check", 7, None, "d1"),
    ],
    vec![9, 8, 7],
)]
#[case::a_hit_keeps_only_the_newest_trace_at_its_hash(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    false,
    vec![
        build_stored("app#check", 9, Some("old"), "d1"),
        build_stored("app#check", 8, Some("h"), "d1"),
        build_stored("app#check", 7, Some("h"), "d1"),
    ],
    vec![8],
)]
#[case::a_hit_without_a_hash_keeps_nothing(
    build_task(None, Some("d1"), CachePolicy::Cached),
    false,
    vec![build_stored("app#check", 9, None, "d1")],
    vec![],
)]
#[case::another_definition_is_not_a_candidate(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    true,
    vec![build_stored("app#check", 9, Some("h"), "d2")],
    vec![],
)]
#[case::another_task_is_not_a_candidate(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    true,
    vec![build_stored("lib#check", 9, Some("h"), "d1")],
    vec![],
)]
#[case::a_task_without_hash_parts_has_no_weak_key(
    build_task(Some("h"), None, CachePolicy::Cached),
    true,
    vec![build_stored("app#check", 9, Some("h"), "d1")],
    vec![],
)]
#[case::a_task_that_is_not_cached_needs_nothing(
    build_task(Some("h"), Some("d1"), CachePolicy::Uncached),
    true,
    vec![build_stored("app#check", 9, Some("h"), "d1")],
    vec![],
)]
fn only_the_traces_the_plan_needs_are_kept(
    #[case] task: TurboTask,
    #[case] missed: bool,
    #[case] offered: Vec<StoredTrace>,
    #[case] kept: Vec<u64>,
) {
    assert_eq!(keep_runs(task, missed, &offered), kept);
}

#[test]
fn nothing_wanted_keeps_nothing() {
    let bundle = StoredBundle {
        traces: vec![build_stored("app#check", 9, Some("h"), "d1")],
    };
    let kept =
        TraceCandidates::default().keep_wanted(bundle, &TraceWanted::default());
    assert_eq!(kept.count_kept(), ReportCount(0));
}
