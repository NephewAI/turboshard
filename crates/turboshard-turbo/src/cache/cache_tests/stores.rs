//! Storing a run's plan through the remote cache, and the stores that fail.

use rstest::rstest;
use turboshard_plan::{RunAttempt, RunId};

use crate::TurboError;
use crate::cache::{RemoteCache, RunKey};
use crate::lib_tests::helpers::WrittenWorkspace;
use crate::settings::TurboSettings;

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
