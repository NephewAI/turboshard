//! Storing a run's plan through the remote cache, and the stores that fail.

use rstest::rstest;
use turboshard_plan::{
    PlanStep, RunAttempt, RunId, ShardName, ShortHash, TaskKey,
};

use crate::TurboError;
use crate::cache::{RemoteCache, RunKey};
use crate::lib_tests::helpers::WrittenWorkspace;
use crate::settings::TurboSettings;
use crate::trace::{
    BundleKey, BundlePart, StoredBundle, StoredTrace, TaskBasis, Trace,
    TraceIdentity, TraceVersion, WeakKey,
};

#[rstest]
#[case::several_values(vec![1, 2, 3])]
#[case::one_value(vec![7])]
#[case::the_extremes(vec![0, u16::MAX])]
#[case::empty_plan(vec![])]
#[tokio::test(flavor = "multi_thread")]
async fn a_stored_plan_reads_back_from_another_cache(#[case] plan: Vec<u16>) {
    let written = WrittenWorkspace::create_empty();
    let key = RunKey {
        repository: format!("owner/repo-{}", written.case),
        run: RunId(42),
        attempt: RunAttempt(1),
        step: build_plan_step("__run"),
    };
    let staging = written.root_dir();
    let staged = staging.join(".turbo/turboshard");
    let first =
        RemoteCache::connect_remote_cache(&written.turbo_settings(), staging)
            .unwrap();
    first.put_plan(&key, &plan).await.unwrap();
    assert!(staged.join(key.derive_plan_hash()).is_dir());
    first.finish_uploads().await.unwrap();
    let late = first.put_plan(&key, &plan).await;
    let again = first.finish_uploads().await;
    let refused =
        matches!((&late, &again), (Err(_), Err(TurboError::Cache(_))));
    assert!(refused, "{late:?} {again:?}");

    let other = tempfile::tempdir().unwrap();
    let second = RemoteCache::connect_remote_cache(
        &written.turbo_settings(),
        other.path().to_path_buf(),
    )
    .unwrap();
    let missing = RunKey {
        attempt: RunAttempt(2),
        ..key.clone()
    };
    assert!(second.has_stored_plan(&key).await.unwrap());
    assert!(!second.has_stored_plan(&missing).await.unwrap());
    let wrong = second.read_plan::<String>(&key).await;
    assert!(matches!(wrong, Err(TurboError::Json(_))), "{wrong:?}");
    let read = second.read_plan::<Vec<u16>>(&key).await.unwrap();
    assert_eq!(read, Some(plan));
    let absent = second.read_plan::<Vec<u16>>(&missing).await.unwrap();
    assert_eq!(absent, None);
    second.finish_uploads().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_cannot_stage_warns_and_stores_nothing() {
    let written = WrittenWorkspace::create_empty();
    let key = RunKey {
        repository: format!("o/fault-{}", written.case),
        run: RunId(1),
        attempt: RunAttempt(1),
        step: build_plan_step("__run"),
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    let settings = written.turbo_settings();
    let cache =
        RemoteCache::connect_remote_cache(&settings, path.clone()).unwrap();
    drop(dir);
    tokio::fs::write(&path, "").await.unwrap();
    let relative = RemoteCache {
        staging: "relative".into(),
        ..cache.clone()
    };
    for cache in [cache, relative] {
        assert!(cache.put_plan(&key, &1u8).await.is_err());
    }
}

fn build_plan_step(action: &str) -> PlanStep {
    PlanStep {
        job: "plan".to_owned(),
        action: action.to_owned(),
    }
}

/// A trace of `app#check` that `run` recorded, holding one read path.
fn build_trace(run: RunId) -> Trace {
    let basis = TaskBasis {
        definition: ShortHash::from("abcd1234"),
        global_inputs: ShortHash::from("g"),
        global: ShortHash::from("g"),
        external: None,
        env: std::collections::BTreeMap::new(),
    };
    Trace {
        version: TraceVersion::Four,
        identity: TraceIdentity {
            task: "app#check".parse::<TaskKey>().unwrap(),
            task_hash: None,
            weak_key: Some(WeakKey::derive_weak_key(&basis)),
            portable_key: None,
            run,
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

/// Builds the key of the first part that a shard of run 42 stores.
fn build_first_key(written: &WrittenWorkspace) -> BundleKey {
    BundleKey {
        repository: format!("owner/repo-{}", written.case),
        run: RunId(42),
        attempt: RunAttempt(1),
        shard: ShardName::from("linux 1/2"),
        part: BundlePart::default(),
    }
}

/// Decodes every trace of `bundle`.
fn decode_all(bundle: &StoredBundle) -> Vec<Trace> {
    bundle
        .traces
        .iter()
        .map(|stored| stored.decode_stored().unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stored_bundle_reads_back_from_another_cache_under_its_own_key() {
    let written = WrittenWorkspace::create_empty();
    let trace = build_trace(RunId(42));
    let bundle = StoredBundle {
        traces: vec![StoredTrace::store_trace(&trace).unwrap()],
    };
    let key = build_first_key(&written);
    let first = RemoteCache::connect_remote_cache(
        &written.turbo_settings(),
        written.root_dir(),
    )
    .unwrap();
    first.put_bundle(&key, &bundle).await.unwrap();
    first.finish_uploads().await.unwrap();
    let other = tempfile::tempdir().unwrap();
    let second = RemoteCache::connect_remote_cache(
        &written.turbo_settings(),
        other.path().to_path_buf(),
    )
    .unwrap();
    let read = second.read_bundle(&key).await.unwrap().unwrap();
    assert_eq!(decode_all(&read), [trace]);
    let later = BundleKey {
        run: RunId(43),
        ..key
    };
    assert_eq!(second.read_bundle(&later).await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn two_steps_of_one_attempt_store_and_read_their_own_plans() {
    let written = WrittenWorkspace::create_empty();
    let first = RunKey {
        repository: format!("owner/repo-{}", written.case),
        run: RunId(42),
        attempt: RunAttempt(1),
        step: build_plan_step("__run"),
    };
    let second = RunKey {
        step: build_plan_step("__run_2"),
        ..first.clone()
    };
    let cache = RemoteCache::connect_remote_cache(
        &written.turbo_settings(),
        written.root_dir(),
    )
    .unwrap();
    cache.put_plan(&first, &"one").await.unwrap();
    cache.put_plan(&second, &"two").await.unwrap();
    cache.finish_uploads().await.unwrap();
    let one = cache.read_plan::<String>(&first).await.unwrap();
    let two = cache.read_plan::<String>(&second).await.unwrap();
    assert_eq!(one.as_deref(), Some("one"));
    assert_eq!(two.as_deref(), Some("two"));
}

const CREDENTIALS: &[(&str, &str)] =
    &[("TURBO_TOKEN", "t"), ("TURBO_TEAMID", "team")];

#[rstest]
#[case::credentials(CREDENTIALS, "{}", true)]
#[case::no_credentials(&[], "{}", false)]
#[case::remote_switched_off(
    CREDENTIALS,
    r#"{"remoteCache": {"enabled": false}}"#,
    false
)]
#[tokio::test(flavor = "multi_thread")]
async fn the_cache_knows_whether_turbo_has_a_remote_store(
    #[case] vars: &[(&str, &str)],
    #[case] turbo_json: &str,
    #[case] expected: bool,
) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("turbo.json");
    tokio::fs::write(file, turbo_json).await.unwrap();
    let settings: TurboSettings = vars
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    let cache =
        RemoteCache::connect_remote_cache(&settings, dir.path().to_path_buf())
            .unwrap();
    assert_eq!(cache.has_remote_store(), expected);
}
