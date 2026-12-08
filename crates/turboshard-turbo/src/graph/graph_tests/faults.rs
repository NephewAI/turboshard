//! Graph loads that fail, and the error that each failure produces.

use rstest::rstest;

use crate::TurboError;
use crate::graph::{GraphWalk, LoadOptions, TaskGraph};
use crate::lib_tests::helpers::{PASSING, WrittenWorkspace};

/// A change to the load options that breaks the load.
type Arrange = fn(&mut LoadOptions);

/// Tells whether an error is the one that the fault causes.
type Names = fn(&TurboError) -> bool;

#[rstest]
#[case::bad_config(
    Some(r#"{"tasks":{"build":{"command":true}}}"#),
    |_: &mut LoadOptions| {},
    |error: &TurboError| matches!(error, TurboError::TurboConfig(_))
)]
#[case::bad_concurrency(
    Some(r#"{"concurrency":"abc","tasks":{"build":{},"test":{}}}"#),
    |_: &mut LoadOptions| {},
    |error: &TurboError| matches!(error, TurboError::TurboOptions(_))
)]
#[case::bad_glob(
    Some(r#"{"tasks":{"build":{"inputs":["["]},"test":{}}}"#),
    |_: &mut LoadOptions| {},
    |error: &TurboError| matches!(error, TurboError::TurboQuery(_))
)]
#[case::unknown_task(
    None,
    |options: &mut LoadOptions| options.tasks.push(String::from("nosuch")),
    |error: &TurboError| matches!(error, TurboError::TurboRun(_))
)]
#[case::bad_base(
    None,
    |options: &mut LoadOptions| {
        options.affected_base = Some(String::from("no-such-ref"));
    },
    |error: &TurboError| matches!(error, TurboError::TurboRun(_))
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_broken_load_fails_with_the_error_of_what_broke(
    #[case] turbo_json: Option<&str>,
    #[case] fault: Arrange,
    #[case] names: Names,
) {
    let written = WrittenWorkspace::write_packages(&[PASSING]);
    if let Some(turbo_json) = turbo_json {
        let path = written.root_dir().join("turbo.json");
        tokio::fs::write(path, turbo_json).await.unwrap();
    }
    let mut options = written.load_options(GraphWalk::Shared);
    fault(&mut options);
    let error = TaskGraph::load_graph(written.turbo_root(), options)
        .await
        .unwrap_err();
    assert!(names(&error), "{error:?}");
}
