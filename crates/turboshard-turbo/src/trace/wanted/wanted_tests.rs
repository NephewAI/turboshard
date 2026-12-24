//! Which stored traces the plan keeps.

use std::collections::BTreeMap;

use rstest::rstest;
use turboshard_plan::{
    AffectedScope, ListingStatus, RunAttempt, RunId, ScriptPresence, ShardName,
    ShortHash, TaskHashParts, TurboTask,
};

use super::*;
use crate::trace::format::{Trace, TraceIdentity, TraceVersion};
use crate::trace::stored::StoredTrace;

/// The task every scenario is about.
fn key() -> TaskKey {
    "app#check".parse().unwrap()
}

/// The weak key of tasks defined as `definition`.
fn weak(definition: &str) -> WeakKey {
    WeakKey::derive_weak_key(&TaskBasis {
        definition: ShortHash::from(definition),
        global_inputs: ShortHash::from("g"),
        global: ShortHash::from("g"),
        external: None,
        env: std::collections::BTreeMap::new(),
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
            global_inputs: ShortHash::from("g"),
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
        outputs: Vec::new(),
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
        version: TraceVersion::Four,
        identity: TraceIdentity {
            task: task.parse().unwrap(),
            task_hash: hash.map(TaskHash::from),
            weak_key: Some(weak(definition)),
            portable_key: None,
            run: RunId(run),
            attempt: RunAttempt(1),
            shard: ShardName::from("s"),
        },
        paths: Vec::new(),
        reads: Vec::new(),
        listings: Vec::new(),
        searched: Vec::new(),
        absent: Vec::new(),
        hidden: Vec::new(),
        links: Vec::new(),
        runner_manifest: None,
        executables: Vec::new(),
    };
    StoredTrace::store_trace(&trace).unwrap()
}

/// What the plan does with `trace` when it needs the traces of the one task
/// `task`, which missed turbo's cache or not.
fn classify_offered(
    task: TurboTask,
    missed: bool,
    trace: &StoredTrace,
) -> Need {
    let tasks = TaskList::new(vec![(key(), task)]).unwrap();
    let missing = if missed {
        BTreeSet::from([key()])
    } else {
        BTreeSet::new()
    };
    TraceWanted::list_wanted(&tasks, &missing).classify(trace.identity())
}

#[rstest]
#[case::a_missed_task_judges_every_candidate(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    true,
    build_stored("app#check", 8, Some("old"), "d1"),
    Need::Judged
)]
#[case::a_hit_records_the_trace_at_its_hash(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    false,
    build_stored("app#check", 8, Some("h"), "d1"),
    Need::Recorded
)]
#[case::a_hit_ignores_a_trace_at_another_hash(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    false,
    build_stored("app#check", 9, Some("old"), "d1"),
    Need::Nothing
)]
#[case::a_hit_without_a_hash_needs_nothing(
    build_task(None, Some("d1"), CachePolicy::Cached),
    false,
    build_stored("app#check", 9, None, "d1"),
    Need::Nothing
)]
#[case::another_definition_is_not_a_candidate(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    true,
    build_stored("app#check", 9, Some("h"), "d2"),
    Need::Nothing
)]
#[case::another_task_is_not_a_candidate(
    build_task(Some("h"), Some("d1"), CachePolicy::Cached),
    true,
    build_stored("lib#check", 9, Some("h"), "d1"),
    Need::Nothing
)]
#[case::a_task_without_hash_parts_has_no_weak_key(
    build_task(Some("h"), None, CachePolicy::Cached),
    true,
    build_stored("app#check", 9, Some("h"), "d1"),
    Need::Nothing
)]
#[case::a_task_that_is_not_cached_needs_nothing(
    build_task(Some("h"), Some("d1"), CachePolicy::Uncached),
    true,
    build_stored("app#check", 9, Some("h"), "d1"),
    Need::Nothing
)]
fn the_plan_needs_only_the_traces_that_could_stand_for_a_task(
    #[case] task: TurboTask,
    #[case] missed: bool,
    #[case] offered: StoredTrace,
    #[case] wanted: Need,
) {
    assert_eq!(classify_offered(task, missed, &offered), wanted);
}

#[test]
fn nothing_wanted_needs_nothing() {
    let offered = build_stored("app#check", 9, Some("h"), "d1");
    assert_eq!(
        TraceWanted::default().classify(offered.identity()),
        Need::Nothing
    );
}

/// The hash parts of a task defined as `d1` whose package installs
/// `installed`.
fn list_parts(installed: &str) -> TaskHashParts {
    TaskHashParts {
        global: ShortHash::from("g"),
        global_inputs: ShortHash::from("g"),
        external: Some(ShortHash::from(installed)),
        definition: ShortHash::from("d1"),
        env: BTreeMap::new(),
    }
}

#[rstest]
#[case::that_installed_the_same(Some("e"), Need::Judged)]
#[case::that_installed_something_else(Some("f"), Need::Nothing)]
#[case::that_did_not_say_what_it_installed(None, Need::Nothing)]
fn a_trace_counts_from_another_architecture(
    #[case] installed: Option<&str>,
    #[case] wanted: Need,
) {
    let task = TurboTask {
        parts: Some(list_parts("e")),
        ..build_task(Some("h"), None, CachePolicy::Cached)
    };
    let stored = build_stored("app#check", 8, Some("old"), "elsewhere");
    let mut trace = stored.decode_stored().unwrap();
    trace.identity.portable_key = installed.map(|installed| {
        let basis = TaskBasis::from_parts(&list_parts(installed));
        WeakKey::derive_portable_key(&basis)
    });
    let stored = StoredTrace::store_trace(&trace).unwrap();
    assert_eq!(classify_offered(task, true, &stored), wanted);
}
