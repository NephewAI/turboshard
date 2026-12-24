//! Storing and reading traces through the mock Actions cache.

use rstest::rstest;
use secrecy::SecretString;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::instrument::WithSubscriber as _;
use tracing_subscriber::filter::LevelFilter;

use turboshard_plan::{
    AffectedScope, CachePolicy, ListingStatus, RunAttempt, RunId,
    ScriptPresence, ShardName, ShortHash, TaskHash, TaskHashParts, TaskKey,
    TaskList, TurboTask, WorkspaceLayout,
};
use turboshard_turbo::{
    BundleKey, BundlePart, Hazard, MemoryHead, RecordedTrace, RemoteCache,
    StoredBundle, StoredTrace, TaskBasis, Trace, TraceBytes, TraceFindings,
    TraceIdentity, TraceJudging, TraceVersion, TurboSettings, WeakKey,
};

use super::*;
use crate::commands::stored::actions_cache::ActionsPlanCache;
use crate::environment::ActionsCacheCredentials;
use crate::lib_tests::helpers::CaptureBuffer;
use crate::lib_tests::helpers::actions_cache::RUNTIME_TOKEN;
use crate::lib_tests::helpers::mock_github::MockGithub;
use crate::logging::LoggingSetup;

/// Opens the case's mock Actions cache as the plan cache.
fn open_store(mock: MockGithub) -> TraceStore {
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
    let credentials = ActionsCacheCredentials {
        endpoint: format!("{}/{}", MockGithub::base_url(), mock.owner()),
        token: SecretString::from(RUNTIME_TOKEN),
    };
    let cache =
        PlanCache::Actions(ActionsPlanCache::connect(&credentials).unwrap());
    TraceStore::new(cache, "o/r".to_owned())
}

/// Holds `trace` as a bundle of one.
fn bundle_trace(trace: &Trace) -> StoredBundle {
    StoredBundle {
        traces: vec![StoredTrace::store_trace(trace).unwrap()],
    }
}

/// Names the cache entry of the first part that the scenarios' shard stores.
fn name_first_entry() -> String {
    let first = BundleKey {
        repository: "o/r".to_owned(),
        run: AT.0,
        attempt: AT.1,
        shard: name_shard(),
        part: BundlePart::default(),
    };
    format!("turboshard-traces-{}", first.derive_bundle_hash())
}

/// Records a clean trace of the task named `name`.
fn record_task(name: &str) -> RecordedTrace {
    let mut trace = build_trace(7, true);
    trace.identity.task = name.parse().unwrap();
    RecordedTrace {
        trace,
        hazards: Vec::new(),
    }
}

/// Stores `traces` as the traces that arrive from the scenarios' shard, parted
/// by `limits`.
async fn upload_all(
    store: &TraceStore,
    limits: PartLimits,
    traces: Vec<RecordedTrace>,
) -> UploadTally {
    let (sender, arriving) = mpsc::unbounded_channel();
    for trace in traces {
        sender.send(trace).unwrap();
    }
    drop(sender);
    store
        .upload_arriving(AT, &name_shard(), limits, arriving)
        .await
}

/// Limits that fill a part at every trace.
const ONE_EACH: PartLimits = PartLimits {
    traces: 1,
    bytes: TraceBytes(u64::MAX),
};

/// Builds a trace of `app#check` that the run `run` recorded.
fn build_trace(run: u64, keyed: bool) -> Trace {
    let basis = TaskBasis {
        definition: ShortHash::from("abcd1234"),
        global_inputs: ShortHash::from("g"),
        global: ShortHash::from("g"),
        external: None,
        env: BTreeMap::new(),
    };
    Trace {
        version: TraceVersion::Four,
        identity: TraceIdentity {
            task: "app#check".parse::<TaskKey>().unwrap(),
            task_hash: None,
            weak_key: keyed.then(|| WeakKey::derive_weak_key(&basis)),
            portable_key: None,
            run: RunId(run),
            attempt: RunAttempt(1),
            shard: ShardName::from("linux-1"),
        },
        paths: vec!["src/a.ts".to_owned()],
        reads: Vec::new(),
        listings: Vec::new(),
        searched: Vec::new(),
        absent: Vec::new(),
        hidden: Vec::new(),
        links: Vec::new(),
        runner_manifest: None,
        executables: Vec::new(),
    }
}

/// Judges the traces of `app#check`, which missed the cache, against a commit
/// with no files, where a trace that read nothing holds.
fn judge_missed_check() -> TraceJudging<MemoryHead> {
    judge_missed(&["app#check"])
}

/// Judges the traces of the tasks named `names` as [`judge_missed_check`]
/// does.
fn judge_missed(names: &[&str]) -> TraceJudging<MemoryHead> {
    let task = TurboTask {
        hash: Some(TaskHash::from("h")),
        parts: Some(TaskHashParts {
            global: ShortHash::from("g"),
            global_inputs: ShortHash::from("g"),
            external: None,
            definition: ShortHash::from("abcd1234"),
            env: BTreeMap::new(),
        }),
        hash_reason: None,
        deps: Vec::new(),
        tags: Vec::new(),
        package_tags: Vec::new(),
        cacheable: CachePolicy::Cached,
        script: ScriptPresence::Present,
        listing: ListingStatus::Listed,
        scope: AffectedScope::Affected,
        pass_through_env: Vec::new(),
        outputs: Vec::new(),
    };
    let keys: BTreeSet<TaskKey> =
        names.iter().map(|name| name.parse().unwrap()).collect();
    let tasks = keys.iter().map(|key| (key.clone(), task.clone()));
    let tasks = TaskList::new(tasks.collect()).unwrap();
    TraceJudging::list_judging(
        Some(MemoryHead::default()),
        WorkspaceLayout::default(),
        &tasks,
        &keys,
    )
}

/// The run of the trace that holds for `app#check`.
fn find_held_run(found: &TraceFindings) -> Option<u64> {
    let key = "app#check".parse::<TaskKey>().unwrap();
    found.matched.get(&key).map(|trace| trace.identity().run.0)
}

/// The run and attempt the scenarios store as.
const AT: (RunId, RunAttempt) = (RunId(7), RunAttempt(1));

/// The shard the scenarios store as.
fn name_shard() -> ShardName {
    ShardName::from("linux 1/2")
}

#[rstest]
#[case::a_clean_trace_is_stored(true, &[], 1)]
#[case::a_trace_with_a_hazard_stays_out(true, &[Hazard::TaskFailed], 0)]
#[case::a_trace_without_a_weak_key_stays_out(false, &[], 0)]
#[tokio::test(flavor = "multi_thread")]
async fn only_a_trace_without_hazards_and_with_a_key_is_stored(
    #[case] keyed: bool,
    #[case] hazards: &[Hazard],
    #[case] stored: usize,
) {
    let wanted = UploadTally {
        stored,
        held_back: 1_usize.saturating_sub(stored),
        failed: 0,
    };
    let mock = MockGithub::open_case();
    let mocks = mock
        .serve_actions_cache_store_named("turboshard-traces-", "\"identity\"");
    let recorded = RecordedTrace {
        trace: build_trace(7, keyed),
        hazards: hazards.to_vec(),
    };
    let tally =
        upload_all(&open_store(mock), PartLimits::default(), vec![recorded])
            .await;
    assert_eq!(tally, wanted);
    assert_eq!(mocks.commit.calls(), wanted.stored);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_refuses_a_trace_counts_it_failed() {
    let mock = MockGithub::open_case();
    let mocks = mock
        .serve_actions_cache_store_named("turboshard-traces-", "never sent");
    let recorded = RecordedTrace {
        trace: build_trace(7, true),
        hazards: Vec::new(),
    };
    let tally =
        upload_all(&open_store(mock), PartLimits::default(), vec![recorded])
            .await;
    assert_eq!(
        tally,
        UploadTally {
            stored: 0,
            held_back: 0,
            failed: 1
        }
    );
    assert_eq!(mocks.commit.calls(), 0);
}

/// Opens a trace store in the mock turbo cache; the staging directory must
/// outlive it.
fn open_turbo_store() -> (TraceStore, tempfile::TempDir) {
    let staging = tempfile::tempdir().unwrap();
    let settings: TurboSettings = MockGithub::open_case()
        .turbo_team_values()
        .into_iter()
        .collect();
    let remote =
        RemoteCache::connect_remote_cache(&settings, staging.path().to_owned())
            .unwrap();
    let store =
        TraceStore::new(PlanCache::Turbo(remote), "o/turbo-r".to_owned());
    (store, staging)
}

/// Lists the runs `runs`, each with the scenarios' one shard.
fn recent_runs(runs: &[u64]) -> Vec<RecentShards> {
    runs.iter()
        .map(|run| RecentShards {
            run: RunId(*run),
            attempt: RunAttempt(1),
            shards: vec![name_shard()],
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turbo_cache_bundle_reads_back_and_a_second_store_fails() {
    let (store, _staging) = open_turbo_store();
    let trace = build_trace(7, true);
    let recorded = RecordedTrace {
        trace: trace.clone(),
        hazards: Vec::new(),
    };
    let limits = PartLimits::default();
    let first = upload_all(&store, limits, vec![recorded.clone()]).await;
    assert_eq!(first.stored, 1);
    let found = store
        .read_recent_traces(&recent_runs(&[7, 6]), async {
            judge_missed_check()
        })
        .await;
    assert_eq!(find_held_run(&found), Some(7));
    let late = upload_all(&store, limits, vec![recorded]).await;
    assert_eq!((late.stored, late.failed), (0, 1));
}

#[rstest]
#[case::each_trace_fills_a_part(ONE_EACH, 3)]
#[case::a_size_fills_a_part(
    PartLimits { traces: 100, bytes: TraceBytes(1) },
    3
)]
#[case::a_few_traces_wait_for_the_last_part(PartLimits::default(), 1)]
#[tokio::test(flavor = "multi_thread")]
async fn a_part_is_stored_each_time_the_limits_are_reached(
    #[case] limits: PartLimits,
    #[case] parts: usize,
) {
    let mock = MockGithub::open_case();
    let mocks = mock
        .serve_actions_cache_store_named("turboshard-traces-", "\"identity\"");
    let traces = ["a#x", "b#x", "c#x"].map(record_task).to_vec();
    let tally = upload_all(&open_store(mock), limits, traces).await;
    assert_eq!((tally.stored, tally.failed), (3, 0));
    assert_eq!(mocks.commit.calls(), parts);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_plan_reads_every_part_up_to_the_first_missing_one() {
    let (store, _staging) = open_turbo_store();
    let beyond = BundleKey {
        part: BundlePart(4),
        ..store.build_bundle_key(AT.0, AT.1, name_shard())
    };
    let hidden = bundle_trace(&record_task("d#x").trace);
    store.cache.put_bundle(&beyond, &hidden).await.unwrap();
    let traces = ["a#x", "b#x", "c#x"].map(record_task).to_vec();
    assert_eq!(upload_all(&store, ONE_EACH, traces).await.stored, 3);
    let found = store
        .read_recent_traces(&recent_runs(&[7]), async {
            judge_missed(&["a#x", "b#x", "c#x", "d#x"])
        })
        .await;
    let held: Vec<String> =
        found.matched.keys().map(ToString::to_string).collect();
    assert_eq!(held, ["a#x", "b#x", "c#x"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_part_leaves_its_number_to_the_next() {
    let mock = MockGithub::open_case();
    let mocks =
        mock.serve_actions_cache_store_named(&name_first_entry(), "kept#x");
    let traces = ["lost#x", "kept#x"].map(record_task).to_vec();
    let tally = upload_all(&open_store(mock), ONE_EACH, traces).await;
    assert_eq!((tally.stored, tally.failed), (1, 1));
    assert_eq!(mocks.commit.calls(), 1);
}

/// Waits until `store` holds the first part of the scenarios' shard.
async fn wait_for_first_part(store: &TraceStore) {
    let key = store.build_bundle_key(AT.0, AT.1, name_shard());
    let read = async {
        while store.cache.read_bundle(&key).await.unwrap().is_none() {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), read)
        .await
        .expect("the part is stored while traces still arrive");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_full_part_is_sent_while_traces_still_arrive() {
    let settings: TurboSettings = MockGithub::open_case()
        .turbo_team_values()
        .into_iter()
        .collect();
    let [writing, reading] = [(); 2].map(|()| {
        let staging = tempfile::tempdir().unwrap();
        let cache = RemoteCache::connect_remote_cache(
            &settings,
            staging.path().to_owned(),
        )
        .unwrap();
        (cache, staging)
    });
    let store = TraceStore::new(
        PlanCache::Turbo(writing.0.clone()),
        "o/sent-r".to_owned(),
    );
    let reader =
        TraceStore::new(PlanCache::Turbo(reading.0), "o/sent-r".to_owned());
    let (sender, arriving) = mpsc::unbounded_channel();
    let shard = name_shard();
    let uploading = store.upload_arriving(AT, &shard, ONE_EACH, arriving);
    let stopping = async {
        sender.send(record_task("a#x")).unwrap();
        wait_for_first_part(&reader).await;
        writing.0.finish_uploads().await.unwrap();
        drop(sender);
    };
    let (tally, ()) = futures::future::join(uploading, stopping).await;
    assert_eq!((tally.stored, tally.failed), (0, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_that_stored_nothing_are_skipped() {
    let mock = MockGithub::open_case();
    let lookups = mock.serve_actions_cache_miss();
    let runs = [RecentShards {
        run: RunId(9),
        attempt: RunAttempt(1),
        shards: vec![name_shard()],
    }];
    let found = open_store(mock)
        .read_recent_traces(&runs, async { judge_missed_check() })
        .await;
    assert_eq!(find_held_run(&found), None);
    assert_eq!(found.missed.len(), 1);
    assert_eq!(lookups.calls(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn carried_traces_are_stored_for_the_next_run() {
    let mock = MockGithub::open_case();
    let mocks = mock
        .serve_actions_cache_store_named("turboshard-traces-", "\"identity\"");
    open_store(mock)
        .carry_traces(
            AT,
            vec![StoredTrace::store_trace(&build_trace(5, true)).unwrap()],
        )
        .await
        .unwrap();
    assert_eq!(mocks.commit.calls(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bundle_the_cache_cannot_decode_is_skipped() {
    let mock = MockGithub::open_case();
    mock.serve_actions_cache_hit("not a bundle");
    let runs = recent_runs(&[7]);
    let found = open_store(mock)
        .read_recent_traces(&runs, async { judge_missed_check() })
        .await;
    assert_eq!(find_held_run(&found), None);
    assert_eq!(found.missed.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trace_of_a_task_the_plan_does_not_need_is_never_decoded() {
    let needed = serde_json::to_value(build_trace(7, true)).unwrap();
    let mut unneeded = needed.clone();
    unneeded["identity"]["task"] = "other#build".into();
    unneeded["paths"] = "not a path table".into();
    let text = serde_json::json!({ "traces": [unneeded, needed] }).to_string();
    let mock = MockGithub::open_case();
    mock.serve_actions_cache_entry(&name_first_entry(), &text);
    let runs = recent_runs(&[7]);
    let found = open_store(mock)
        .read_recent_traces(&runs, async { judge_missed_check() })
        .await;
    assert_eq!(find_held_run(&found), Some(7));
}

#[tokio::test(flavor = "multi_thread")]
async fn reading_logs_how_many_bundles_and_settled_tasks_it_reached() {
    let mock = MockGithub::open_case();
    let bundle = bundle_trace(&build_trace(7, true));
    let text = serde_json::to_string(&bundle).unwrap();
    mock.serve_actions_cache_entry(&name_first_entry(), &text);
    let runs = recent_runs(&[7]);
    let seen = CaptureBuffer::default();
    let logging = LoggingSetup::with_level(LevelFilter::WARN);
    let found = open_store(mock)
        .read_recent_traces(&runs, async { judge_missed_check() })
        .with_subscriber(logging.build_subscriber(seen.clone()))
        .await;
    assert_eq!(find_held_run(&found), Some(7));
    let text = seen.written_text();
    assert!(text.contains("read and matched 1 of 2 trace bundles (0 MB of"));
    assert!(text.contains("read and matched 2 of 2 trace bundles (0 MB of"));
    assert!(text.contains("traces), 1 tasks settled"));
}
