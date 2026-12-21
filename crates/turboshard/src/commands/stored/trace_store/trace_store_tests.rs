//! Storing and reading traces through the mock Actions cache.

use rstest::rstest;
use secrecy::SecretString;
use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{
    AffectedScope, CachePolicy, ListingStatus, ReportCount, RunAttempt, RunId,
    ScriptPresence, ShardName, ShortHash, TaskHash, TaskHashParts, TaskKey,
    TaskList, TurboTask,
};
use turboshard_turbo::{
    Hazard, RecordedTrace, RemoteCache, StoredTrace, TaskBasis, Trace,
    TraceCandidates, TraceIdentity, TraceVersion, TraceWanted, TurboSettings,
    WeakKey,
};

use super::*;
use crate::commands::stored::actions_cache::ActionsPlanCache;
use crate::environment::ActionsCacheCredentials;
use crate::lib_tests::helpers::actions_cache::RUNTIME_TOKEN;
use crate::lib_tests::helpers::mock_github::MockGithub;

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

/// Builds a trace of `app#check` that the run `run` recorded.
fn build_trace(run: u64, keyed: bool) -> Trace {
    let basis = TaskBasis {
        definition: ShortHash::from("abcd1234"),
    };
    Trace {
        version: TraceVersion::One,
        identity: TraceIdentity {
            task: "app#check".parse::<TaskKey>().unwrap(),
            task_hash: None,
            weak_key: keyed.then(|| WeakKey::derive_weak_key(&basis)),
            run: RunId(run),
            attempt: RunAttempt(1),
            shard: ShardName::from("linux-1"),
        },
        paths: vec!["src/a.ts".to_owned()],
        reads: Vec::new(),
        listings: Vec::new(),
        absent: Vec::new(),
        executables: Vec::new(),
        resolutions: Vec::new(),
        outside: Vec::new(),
        manifests: Vec::new(),
        whole_listings: Vec::new(),
    }
}

/// What the plan needs of the traces of `app#check` when it missed the cache.
fn want_missed_check() -> TraceWanted {
    let task = TurboTask {
        hash: Some(TaskHash::from("h")),
        parts: Some(TaskHashParts {
            global: ShortHash::from("g"),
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
    };
    let key = "app#check".parse::<TaskKey>().unwrap();
    let tasks = TaskList::new(vec![(key.clone(), task)]).unwrap();
    TraceWanted::list_wanted(&tasks, &BTreeSet::from([key]))
}

/// The runs of the traces kept for `app#check`, in order.
fn list_kept_runs(kept: &TraceCandidates) -> Vec<u64> {
    let key = "app#check".parse::<TaskKey>().unwrap();
    kept.list_task_candidates(&key)
        .iter()
        .map(|trace| trace.identity().run.0)
        .collect()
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
    let tally = open_store(mock)
        .upload_traces(AT, &name_shard(), &[recorded])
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
    let tally = open_store(mock)
        .upload_traces(AT, &name_shard(), &[recorded])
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
    let first = store
        .upload_traces(AT, &name_shard(), std::slice::from_ref(&recorded))
        .await;
    assert_eq!(first.stored, 1);
    let found = store
        .read_recent_traces(&recent_runs(&[7, 6]), async {
            want_missed_check()
        })
        .await;
    assert_eq!(list_kept_runs(&found), [7]);
    let late = store.upload_traces(AT, &name_shard(), &[recorded]).await;
    assert_eq!((late.stored, late.failed), (0, 1));
}

#[rstest]
#[case::two_shards_and_the_carried_bundle(2, 3)]
#[case::no_shards_still_ask_for_the_carried_bundle(0, 1)]
#[tokio::test(flavor = "multi_thread")]
async fn a_run_costs_one_request_per_shard_and_one_for_carried_traces(
    #[case] shards: usize,
    #[case] requests: usize,
) {
    let mock = MockGithub::open_case();
    let bundle = TraceBundle {
        traces: vec![build_trace(7, true)],
    };
    let lookups =
        mock.serve_actions_cache_hit(&bundle.encode_bundle().unwrap());
    let runs = [RecentShards {
        run: RunId(7),
        attempt: RunAttempt(1),
        shards: (0..shards)
            .map(|n| ShardName::from(format!("s{n}")))
            .collect(),
    }];
    let found = open_store(mock)
        .read_recent_traces(&runs, async { want_missed_check() })
        .await;
    assert_eq!(found.count_kept(), ReportCount::from(requests));
    assert_eq!(lookups.calls(), requests);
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
        .read_recent_traces(&runs, async { want_missed_check() })
        .await;
    assert_eq!(found.count_kept(), ReportCount(0));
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
        .read_recent_traces(&runs, async { want_missed_check() })
        .await;
    assert_eq!(found.count_kept(), ReportCount(0));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trace_of_a_task_the_plan_does_not_need_is_never_decoded() {
    let needed = serde_json::to_value(build_trace(7, true)).unwrap();
    let mut unneeded = needed.clone();
    unneeded["identity"]["task"] = "other#build".into();
    unneeded["paths"] = "not a path table".into();
    let text = serde_json::json!({ "traces": [unneeded, needed] }).to_string();
    let mock = MockGithub::open_case();
    mock.serve_actions_cache_hit(&text);
    let runs = recent_runs(&[7]);
    let found = open_store(mock)
        .read_recent_traces(&runs, async { want_missed_check() })
        .await;
    assert_eq!(found.count_kept(), ReportCount(2));
    assert_eq!(list_kept_runs(&found), [7, 7]);
}
