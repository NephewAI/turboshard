//! Storing and reading traces through the mock Actions cache.

use rstest::rstest;
use secrecy::SecretString;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};
use turboshard_turbo::{
    Hazard, RecordedTrace, RemoteCache, TaskBasis, Trace, TraceIdentity,
    TraceJson, TraceVersion, TurboSettings, WeakKey,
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
        command: "vitest".to_owned(),
        definition: "{}".to_owned(),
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
    }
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
        .serve_actions_cache_store_named("turboshard-trace-", "\"identity\"");
    let recorded = RecordedTrace {
        trace: build_trace(7, keyed),
        hazards: hazards.to_vec(),
    };
    let tally = open_store(mock).upload_traces(&[recorded]).await;
    assert_eq!(tally, wanted);
    assert_eq!(mocks.commit.calls(), wanted.stored);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_refuses_a_trace_counts_it_failed() {
    let mock = MockGithub::open_case();
    let mocks =
        mock.serve_actions_cache_store_named("turboshard-trace-", "never sent");
    let recorded = RecordedTrace {
        trace: build_trace(7, true),
        hazards: Vec::new(),
    };
    let tally = open_store(mock).upload_traces(&[recorded]).await;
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

#[rstest]
#[case::the_five_newest_of_eight(8, 5)]
#[case::fewer_than_five(3, 3)]
#[case::none(0, 0)]
#[tokio::test(flavor = "multi_thread")]
async fn at_most_five_candidates_are_read_newest_first(
    #[case] recent: u64,
    #[case] wanted: usize,
) {
    let mock = MockGithub::open_case();
    let trace = build_trace(7, true);
    let lookups = mock.serve_actions_cache_hit(
        TraceJson::encode_trace(&trace).unwrap().as_text(),
    );
    let runs: Vec<_> = (0..recent)
        .map(|n| (RunId(100_u64.saturating_sub(n)), RunAttempt(1)))
        .collect();
    let weak = trace.identity.weak_key.clone().unwrap();
    let found = open_store(mock)
        .read_candidates(&trace.identity.task, &weak, &runs)
        .await
        .unwrap();
    assert_eq!(found.len(), wanted);
    assert!(found.iter().all(|candidate| candidate == &trace));
    assert_eq!(lookups.calls(), wanted);
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_that_stored_nothing_are_skipped() {
    let mock = MockGithub::open_case();
    let lookups = mock.serve_actions_cache_miss();
    let trace = build_trace(7, true);
    let weak = trace.identity.weak_key.clone().unwrap();
    let runs = [(RunId(9), RunAttempt(1)), (RunId(8), RunAttempt(1))];
    let found = open_store(mock)
        .read_candidates(&trace.identity.task, &weak, &runs)
        .await
        .unwrap();
    assert!(found.is_empty());
    assert_eq!(lookups.calls(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trace_stored_in_the_turbo_cache_reads_back_and_a_second_store_fails()
{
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
    let trace = build_trace(7, true);
    let recorded = RecordedTrace {
        trace: trace.clone(),
        hazards: Vec::new(),
    };
    let first = store.upload_traces(std::slice::from_ref(&recorded)).await;
    assert_eq!(first.stored, 1);
    let weak = trace.identity.weak_key.clone().unwrap();
    let runs = [(RunId(7), RunAttempt(1)), (RunId(6), RunAttempt(1))];
    let found = store
        .read_candidates(&trace.identity.task, &weak, &runs)
        .await
        .unwrap();
    assert_eq!(found, vec![trace]);
    let late = store.upload_traces(&[recorded]).await;
    assert_eq!((late.stored, late.failed), (0, 1));
}
