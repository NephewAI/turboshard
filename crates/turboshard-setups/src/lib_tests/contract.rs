//! This module runs the repository's contract fixture actions through setups.

use std::collections::BTreeSet;

use secrecy::SecretString;

use super::helpers::{SceneBuilder, TestRepo, pick_caps, pick_env_of};
use crate::{ConditionStatus, PostResult, SetupRecipe};

/// Reads what the two actions left, which the runner documents.
const REPORT: &str = concat!(
    "- shell: bash\n  run: |\n",
    "    echo \"CONTRACT output.composite=",
    "${{ steps.composite.outputs.result }}\"\n",
    "    echo \"CONTRACT output.js=${{ steps.js.outputs.result }}\"\n",
    "    echo \"CONTRACT path.composite=$(contract-composite)\"\n",
    "    echo \"CONTRACT path.js=$(contract-js)\"\n",
    "    echo \"CONTRACT env.composite=$CONTRACT_COMPOSITE_ENV\"\n",
    "    echo \"CONTRACT env.js=$CONTRACT_JS_ENV\"\n",
    "    echo \"CONTRACT token=${{ github.token }}\"\n"
);

fn sorted_lines(repo: &TestRepo) -> BTreeSet<String> {
    repo.printed_lines("CONTRACT ").into_iter().collect()
}

fn contract_setups() -> Vec<SetupRecipe> {
    let who = [("who", "ada")];
    let action = |name: &str| {
        let path = format!(".github/actions/contract/{name}");
        SetupRecipe::from_local_action(name, &path, &who).unwrap()
    };
    vec![
        action("composite"),
        action("js"),
        SetupRecipe::from_steps_yaml("report", REPORT),
    ]
}

#[tokio::test(flavor = "multi_thread")]
async fn contract_actions_leave_what_the_runner_documents() {
    let repo = TestRepo::new().unwrap();
    repo.copy_actions("contract").unwrap();
    let contexts = SceneBuilder::from_repo(&repo)
        .with_token(SecretString::from("contract-token"))
        .build_contexts()
        .unwrap();
    let setups = contract_setups();
    let running = TestRepo::start_setups_with(setups, &["report"], contexts);
    let needs = pick_caps(&["composite", "js", "report"]);
    let exports = running.wait_for(&needs).await.unwrap();
    let main = sorted_lines(&repo);
    insta::assert_snapshot!(
        "contract_main_lines",
        main.iter().cloned().collect::<Vec<_>>().join("\n")
    );
    let envs = ["CONTRACT_COMPOSITE_ENV", "CONTRACT_JS_ENV"]
        .map(|name| pick_env_of(&exports, name));
    assert_eq!(envs, [Some("ada".to_owned()), Some("ada".to_owned())]);
    assert_eq!(exports.path.len(), 2);
    let outcomes = running.finish_posts(ConditionStatus::Success).await;
    assert!(outcomes.iter().all(|o| o.result == PostResult::Succeeded));
    let post: Vec<_> = sorted_lines(&repo).difference(&main).cloned().collect();
    insta::assert_snapshot!("contract_post_lines", post.join("\n"));
}
