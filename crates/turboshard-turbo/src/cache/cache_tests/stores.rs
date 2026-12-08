//! Storing a run's plan and failed list through the remote cache, and the
//! stores that fail.

use rstest::rstest;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};

use crate::TurboError;
use crate::cache::{FailedRecord, RemoteCache, RunKey};
use crate::lib_tests::helpers::WrittenWorkspace;

/// Returns the record of a failed task.
fn record_failure(package: &str, task: &str, error: &str) -> FailedRecord {
    FailedRecord {
        task: TaskKey {
            package: package.into(),
            task: task.into(),
        },
        error: error.to_owned(),
    }
}

#[rstest]
#[case::no_failures("linux 1/2", vec![], vec![1, 2, 3])]
#[case::one_failure(
    "linux 1/2",
    vec![record_failure("web", "build", "FAIL boom")],
    vec![7]
)]
#[case::several_failures_and_a_decorated_shard_name(
    "linux 3/9 · test",
    vec![
        record_failure("web", "build", "FAIL boom"),
        record_failure("api", "test", ""),
        record_failure("docs", "lint", "naïve · error"),
    ],
    vec![0, u16::MAX]
)]
#[case::empty_plan("shard", vec![], vec![])]
#[tokio::test(flavor = "multi_thread")]
async fn a_stored_plan_and_failed_list_read_back_from_another_cache(
    #[case] shard: &str,
    #[case] failed: Vec<FailedRecord>,
    #[case] plan: Vec<u16>,
) {
    let written = WrittenWorkspace::create_empty();
    let shard = ShardName::from(shard);
    let key = RunKey {
        repository: format!("owner/repo-{}", written.case),
        run: RunId(42),
        attempt: RunAttempt(1),
    };
    let staging = written.root_dir();
    let staged = staging.join(".turbo/turboshard");
    let first =
        RemoteCache::connect_remote_cache(&written.turbo_settings(), staging)
            .unwrap();
    first.put_plan(&key, &plan).await.unwrap();
    assert!(staged.join(key.derive_plan_hash()).is_dir());
    first.put_failed(&key, &shard, &failed).await.unwrap();
    assert!(staged.join(key.derive_failed_hash(&shard)).is_dir());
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
    let wrong = second.read_plan::<String>(&key).await;
    assert!(matches!(wrong, Err(TurboError::Json(_))), "{wrong:?}");
    let read = (
        second.read_plan::<Vec<u16>>(&key).await.unwrap(),
        second.read_failed(&key, &shard).await.unwrap(),
    );
    assert_eq!(read, (Some(plan), Some(failed)));
    let absent = (
        second.read_plan::<Vec<u16>>(&missing).await.unwrap(),
        second.read_failed(&missing, &shard).await.unwrap(),
    );
    assert_eq!(absent, (None, None));
    second.finish_uploads().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_cannot_stage_warns_and_stores_nothing() {
    let written = WrittenWorkspace::create_empty();
    let key = RunKey {
        repository: format!("o/fault-{}", written.case),
        run: RunId(1),
        attempt: RunAttempt(1),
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
        let put = cache.put_failed(&key, &ShardName::from("shard"), &[]).await;
        assert!(put.is_err());
    }
}
