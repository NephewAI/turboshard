//! This module checks that post steps run with the last registered first, each
//! judged by its condition and the status in which the shard ends.

use rstest::rstest;

use super::helpers::TestRepo;
use crate::ConditionStatus::{self, Cancelled, Failure, Success};
use crate::{PostResult, SetupRecipe};

/// The `post-if` written in each of five actions, which end in `chain-<n>`.
const POST_IF: [(&str, &str); 5] = [
    ("success", "  post-if: success()\n"),
    ("failure", "  post-if: failure()\n"),
    ("always", "  post-if: always()\n"),
    ("cancelled", "  post-if: cancelled()\n"),
    ("default", ""),
];

#[rstest]
#[case::success(Success, &["POST s4", "POST s2", "POST s0"], 2)]
#[case::failure(Failure, &["POST s4", "POST s2", "POST s1"], 2)]
#[case::cancelled(Cancelled, &["POST s4", "POST s3", "POST s2"], 2)]
#[tokio::test(flavor = "multi_thread")]
async fn posts_run_last_registered_first_each_by_its_post_if(
    #[case] status: ConditionStatus,
    #[case] printed: &[&str],
    #[case] skipped: usize,
) {
    let repo = TestRepo::new().unwrap();
    let js = concat!(
        "if (process.env.STATE_r) {\n",
        "  console.log('POST ' + process.env.INPUT_TAG);\n",
        "} else {\n",
        "  require('node:fs').appendFileSync(process.env.GITHUB_STATE, ",
        "'r=1\\n');\n",
        "}\n"
    );
    let mut setups: Vec<SetupRecipe> = Vec::new();
    for (n, (name, post_if)) in POST_IF.iter().enumerate() {
        let dir = format!(".github/actions/post-{name}");
        let yaml = format!(
            concat!(
                "name: post\ninputs:\n  tag: {{}}\nruns:\n  using: node24\n",
                "  main: index.js\n  post: index.js\n{}"
            ),
            post_if
        );
        repo.write_file(&format!("{dir}/action.yml"), &yaml)
            .unwrap();
        repo.write_file(&format!("{dir}/index.js"), js).unwrap();
        let tag = format!("s{n}");
        let setup =
            SetupRecipe::from_local_action(&tag, &dir, &[("tag", &tag)])
                .unwrap();
        setups.push(match n.checked_sub(1) {
            Some(before) => setup.with_waits_after(&[&format!("s{before}")]),
            None => setup,
        });
    }
    let running = repo.run_ready(setups, &["s4"]).await;
    let outcomes = running.finish_posts(status).await;
    assert_eq!(repo.printed_lines("POST "), printed);
    let skips = outcomes.iter().filter(|o| o.result == PostResult::Skipped);
    assert_eq!(skips.count(), skipped);
}

#[rstest]
#[case::success_if(Some("success()"), &[Success])]
#[case::failure_if(Some("failure()"), &[Failure])]
#[case::always_if(Some("always()"), &[Success, Failure, Cancelled])]
#[case::cancelled_if(Some("cancelled()"), &[Cancelled])]
#[case::no_if(None, &[Success, Failure, Cancelled])]
#[tokio::test(flavor = "multi_thread")]
async fn inline_post_steps_run_by_the_shard_status_and_their_if(
    #[case] condition: Option<&str>,
    #[case] runs_on: &[ConditionStatus],
) {
    for status in [Success, Failure, Cancelled] {
        let repo = TestRepo::new().unwrap();
        let condition = condition.map(|c| format!("  if: {c}\n"));
        let post = format!(
            "- run: echo \"POST inline\"\n{}- run: exit 1\n",
            condition.unwrap_or_default()
        );
        let setup = SetupRecipe::from_steps_yaml("s", "- run: echo STEP\n")
            .with_post_yaml(&post);
        let running = repo.run_ready(vec![setup], &["s"]).await;
        let outcomes = running.finish_posts(status).await;
        let failed = outcomes
            .iter()
            .all(|outcome| matches!(outcome.result, PostResult::Failed(_)));
        assert!(failed, "the exit 1 post step must be reported as failed");
        let expected =
            runs_on.contains(&status).then(|| "POST inline".to_owned());
        assert_eq!(repo.printed_lines("POST "), Vec::from_iter(expected));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn inline_post_steps_run_last_setup_first_and_read_outputs_and_env() {
    let repo = TestRepo::new().unwrap();
    let first_steps = concat!(
        "- run: sleep 0.3\n- id: made\n  run: |\n",
        "    echo \"value=v7\" >> \"$GITHUB_OUTPUT\"\n",
        "    echo \"KEY=k\" >> \"$GITHUB_ENV\"\n",
    );
    let first_post =
        "- run: echo \"POST a $KEY ${{ steps.made.outputs.value }}\"\n";
    let first = SetupRecipe::from_steps_yaml("a", first_steps)
        .with_post_yaml(first_post);
    let second = SetupRecipe::from_steps_yaml("b", "- run: echo STEP\n")
        .with_post_yaml("- run: echo \"POST b\"\n");
    let running = repo.run_ready(vec![first, second], &["a", "b"]).await;
    running.finish_posts(Success).await;
    assert_eq!(repo.printed_lines("POST "), ["POST b", "POST a k v7"]);
}
