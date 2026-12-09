//! This module checks steps that are skipped, that fail or that are let
//! through.

use rstest::rstest;

use super::helpers::{TestRepo, pick_caps};
use crate::SetupRecipe;

const NO_IF: &str = "";
const IF_FALSE: &str = "  if: false\n";
const IF_HOLDS: &str = "  if: ${{ matrix.name == 'test 1/1' }}\n";
const IF_FAILS: &str = "  if: matrix.name == 'other'\n";

const NO_TOLERANCE: &str = "";
const TOLERATE: &str = "  continue-on-error: true\n";
const TOLERATE_HOLDS: &str =
    "  continue-on-error: ${{ matrix.name == 'test 1/1' }}\n";
const DO_NOT_TOLERATE: &str = "  continue-on-error: false\n";

#[rstest]
#[case::runs_and_fails(NO_IF, NO_TOLERANCE, "failure/failure")]
#[case::runs_tolerated(NO_IF, TOLERATE, "failure/success")]
#[case::runs_tolerated_by_expression(NO_IF, TOLERATE_HOLDS, "failure/success")]
#[case::runs_and_is_not_tolerated(NO_IF, DO_NOT_TOLERATE, "failure/failure")]
#[case::if_holds_and_fails(IF_HOLDS, NO_TOLERANCE, "failure/failure")]
#[case::if_holds_tolerated(IF_HOLDS, TOLERATE, "failure/success")]
#[case::if_holds_tolerated_by_expression(
    IF_HOLDS,
    TOLERATE_HOLDS,
    "failure/success"
)]
#[case::if_holds_not_tolerated(IF_HOLDS, DO_NOT_TOLERATE, "failure/failure")]
#[case::if_false_skips(IF_FALSE, NO_TOLERANCE, "skipped/skipped")]
#[case::if_false_skips_though_tolerated(IF_FALSE, TOLERATE, "skipped/skipped")]
#[case::if_false_skips_by_tolerance_expression(
    IF_FALSE,
    TOLERATE_HOLDS,
    "skipped/skipped"
)]
#[case::if_false_skips_untolerated(
    IF_FALSE,
    DO_NOT_TOLERATE,
    "skipped/skipped"
)]
#[case::if_fails_skips(IF_FAILS, NO_TOLERANCE, "skipped/skipped")]
#[case::if_fails_skips_though_tolerated(IF_FAILS, TOLERATE, "skipped/skipped")]
#[case::if_fails_skips_by_tolerance_expression(
    IF_FAILS,
    TOLERATE_HOLDS,
    "skipped/skipped"
)]
#[case::if_fails_skips_untolerated(
    IF_FAILS,
    DO_NOT_TOLERATE,
    "skipped/skipped"
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_failing_step_is_skipped_by_its_if_and_tolerated_by_its_setting(
    #[case] when: &str,
    #[case] tolerate: &str,
    #[case] recorded: &str,
) {
    let repo = TestRepo::new().unwrap();
    repo.write_file("sub/mark.txt", "m").unwrap();
    let steps = format!(
        concat!(
            "- id: a\n  shell: ${{{{ 'bash' }}}}\n  working-directory: sub\n",
            "{}{}  run: echo \"DIR $(cat mark.txt)\"; exit 1\n",
            "- if: always()\n",
            "  run: echo \"TOL ${{{{ steps.a.outcome }}}}/",
            "${{{{ steps.a.conclusion }}}}\"\n"
        ),
        when, tolerate
    );
    let setup = SetupRecipe::from_steps_yaml("tol", &steps);
    let running = repo.start_setups(vec![setup], &["tol"]);
    let waited = running.wait_for(&pick_caps(&["tol"])).await;
    let printed = repo.printed_output();
    assert_eq!(waited.is_err(), recorded == "failure/failure");
    assert_eq!(printed.contains("DIR m"), !recorded.starts_with("skipped"));
    assert!(printed.contains(&format!("TOL {recorded}")), "{printed}");
    assert_eq!(printed.contains("ignored: "), recorded == "failure/success");
}

#[rstest]
#[case::removed("rm -rf \"$(dirname \"$GITHUB_OUTPUT\")\"", Some("read "))]
#[case::kept("true", None)]
#[tokio::test(flavor = "multi_thread")]
async fn a_step_that_removes_its_files_fails_its_setup_on_reading_them_back(
    #[case] script: &str,
    #[case] failure: Option<&str>,
) {
    let repo = TestRepo::new().unwrap();
    let steps = format!("- shell: bash\n  run: {script}\n");
    let setup = SetupRecipe::from_steps_yaml("v", &steps);
    let running = repo.start_setups(vec![setup], &["v"]);
    let waited = running.wait_for(&pick_caps(&["v"])).await;
    let reason = waited.err().map(|failed| failed.reason);
    assert_eq!(reason.is_some(), failure.is_some());
    if let (Some(reason), Some(said)) = (reason, failure) {
        assert!(reason.contains(said), "{reason}");
    }
}

#[rstest]
#[case::empty_name("=v", None)]
#[case::carriage_return("a\\rb=v", None)]
#[case::lone_angle("a<b=v", None)]
#[case::nul("a\\0b=v", Some("start "))]
#[tokio::test(flavor = "multi_thread")]
async fn an_odd_env_name_reaches_the_next_step_or_fails_it_cleanly(
    #[case] line: &str,
    #[case] failure: Option<&str>,
) {
    let repo = TestRepo::new().unwrap();
    let write = format!("printf '{line}\\n' >> \"$GITHUB_ENV\"");
    let steps = format!(
        "- shell: bash\n  run: {write}\n- shell: bash\n  run: 'true'\n"
    );
    let setup = SetupRecipe::from_steps_yaml("v", &steps);
    let running = repo.start_setups(vec![setup], &["v"]);
    let waited = running.wait_for(&pick_caps(&["v"])).await;
    let reason = waited.err().map(|failed| failed.reason);
    assert_eq!(reason.is_some(), failure.is_some(), "{reason:?}");
    if let (Some(reason), Some(said)) = (reason, failure) {
        assert!(reason.contains(said), "{reason}");
    }
}
