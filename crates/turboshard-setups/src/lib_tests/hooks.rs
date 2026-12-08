//! This module checks the `pre` and `post` steps of a node action, by their
//! conditions and failures.

use std::mem::discriminant;

use rstest::rstest;

use super::helpers::{TestRepo, pick_caps};
use crate::{ConditionStatus, PostResult, SetupRecipe};

const NO_PRE_IF: &str = "";
const PRE_IF_FALSE: &str = "  pre-if: false\n";
const PRE_IF_TRUE: &str = "  pre-if: true\n";
const PRE_IF_SUCCESS: &str = "  pre-if: success()\n";

const NO_POST_IF: &str = "";
const POST_IF_TRUE: &str = "  post-if: true\n";
const POST_IF_FALSE: &str = "  post-if: false\n";
const POST_IF_BROKEN: &str = "  post-if: fromJSON('{')\n";

fn failed(text: &str) -> PostResult {
    PostResult::Failed(text.into())
}

#[rstest]
#[case::all_run(
    NO_PRE_IF,
    NO_POST_IF,
    "none",
    "pre main post",
    Some(PostResult::Succeeded)
)]
#[case::pre_if_true(
    PRE_IF_TRUE,
    NO_POST_IF,
    "none",
    "pre main post",
    Some(PostResult::Succeeded)
)]
#[case::pre_if_success(
    PRE_IF_SUCCESS,
    NO_POST_IF,
    "none",
    "pre main post",
    Some(PostResult::Succeeded)
)]
#[case::pre_if_false_skips_pre(
    PRE_IF_FALSE,
    NO_POST_IF,
    "none",
    "main post",
    Some(PostResult::Succeeded)
)]
#[case::post_if_true(
    NO_PRE_IF,
    POST_IF_TRUE,
    "none",
    "pre main post",
    Some(PostResult::Succeeded)
)]
#[case::post_if_false_skips_post(
    NO_PRE_IF,
    POST_IF_FALSE,
    "none",
    "pre main",
    Some(PostResult::Skipped)
)]
#[case::post_if_broken_fails_post(
    NO_PRE_IF,
    POST_IF_BROKEN,
    "none",
    "pre main",
    Some(failed("Error parsing JSON"))
)]
#[case::failed_pre_stops_the_action(NO_PRE_IF, NO_POST_IF, "pre", "pre", None)]
#[case::failed_pre_registers_no_post(
    PRE_IF_TRUE,
    POST_IF_FALSE,
    "pre",
    "pre",
    None
)]
#[case::failed_pre_is_skipped(
    PRE_IF_FALSE,
    NO_POST_IF,
    "pre",
    "main post",
    Some(PostResult::Succeeded)
)]
#[case::failed_post_is_reported(
    NO_PRE_IF,
    NO_POST_IF,
    "post",
    "pre main post",
    Some(failed("exit status: 1"))
)]
#[case::failed_post_is_skipped(
    NO_PRE_IF,
    POST_IF_FALSE,
    "post",
    "pre main",
    Some(PostResult::Skipped)
)]
#[case::broken_post_if_wins_over_failing_post(
    NO_PRE_IF,
    POST_IF_BROKEN,
    "post",
    "pre main",
    Some(failed("Error parsing JSON"))
)]
#[case::failed_post_after_skipped_pre(
    PRE_IF_FALSE,
    POST_IF_TRUE,
    "post",
    "main post",
    Some(failed("exit status: 1"))
)]
#[case::everything_skipped(
    PRE_IF_FALSE,
    POST_IF_FALSE,
    "none",
    "main",
    Some(PostResult::Skipped)
)]
#[tokio::test(flavor = "multi_thread")]
async fn hooks_run_by_their_conditions_and_a_failed_pre_stops_the_action(
    #[case] pre_if: &str,
    #[case] post_if: &str,
    #[case] fail: &str,
    #[case] phases: &str,
    #[case] post: Option<PostResult>,
) {
    let repo = TestRepo::new().unwrap();
    let yaml = format!(
        concat!(
            "name: hooks\ninputs:\n  fail:\n    default: none\nruns:\n",
            "  using: node24\n  pre: pre.js\n  main: main.js\n",
            "  post: post.js\n{}{}"
        ),
        pre_if, post_if
    );
    repo.write_file(".github/actions/hooks/action.yml", &yaml)
        .unwrap();
    for phase in ["pre", "main", "post"] {
        let js = format!(
            concat!(
                "console.log('HOOK {phase} ' + process.env.INPUT_FAIL);\n",
                "if (process.env.INPUT_FAIL === '{phase}') process.exit(1);\n"
            ),
            phase = phase
        );
        repo.write_file(&format!(".github/actions/hooks/{phase}.js"), &js)
            .unwrap();
    }
    let setup = SetupRecipe::from_local_action(
        "hooks",
        ".github/actions/hooks",
        &[("fail", fail)],
    )
    .unwrap();
    let running = repo.start_setups(vec![setup], &["hooks"]);
    let waited = running.wait_for(&pick_caps(&["hooks"])).await;
    let outcomes = running.finish_posts(ConditionStatus::Success).await;
    let said = repo.printed_lines("HOOK ");
    let want = phases
        .split(' ')
        .map(|phase| format!("HOOK {phase} {fail}"));
    assert_eq!(said, want.collect::<Vec<_>>());
    assert_eq!(waited.is_err(), phases == "pre" && fail == "pre");
    let got = outcomes.iter().map(|outcome| discriminant(&outcome.result));
    assert!(got.eq(post.iter().map(discriminant)), "{outcomes:?}");
    let reason = |result: &PostResult| match result {
        PostResult::Failed(text) => Some(text.clone()),
        _ => None,
    };
    let reasons = outcomes.iter().filter_map(|o| reason(&o.result));
    let wanted = post.iter().filter_map(reason);
    assert!(
        reasons.zip(wanted).all(|(got, want)| got.contains(&want)),
        "{outcomes:?}"
    );
}
