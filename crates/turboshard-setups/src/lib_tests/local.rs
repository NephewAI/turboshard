//! This module checks that a local action that cannot run says why.

use rstest::rstest;

use super::helpers::{SceneBuilder, TestRepo, pick_caps};
use crate::{BaseEnv, SetupRecipe};

#[rstest]
#[case::missing(None, "has no action.yml")]
#[case::garbled(Some("runs: ["), "isn't a valid action")]
#[case::docker(
    Some("name: x\nruns:\n  using: docker\n  image: x\n"),
    "`./.github/actions/act` is a Docker action"
)]
#[case::python(
    Some("name: x\nruns:\n  using: python\n  main: x\n"),
    "'using: python' is not supported"
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_local_action_that_cannot_run_says_why(
    #[case] action: Option<&str>,
    #[case] failure: &str,
) {
    let repo = TestRepo::new().unwrap();
    if let Some(action) = action {
        repo.write_file(".github/actions/act/action.yml", action)
            .unwrap();
    }
    let setup =
        SetupRecipe::from_local_action("act", ".github/actions/act", &[])
            .unwrap();
    let running = repo.start_setups(vec![setup], &["act"]);
    let waited = running.wait_for(&pick_caps(&["act"])).await;
    let reason = waited.unwrap_err().reason;
    assert!(reason.contains(failure), "{reason}");
}

#[rstest]
#[case::the_repository_root("", "")]
#[case::a_path_that_climbs("../outside", "../outside")]
#[tokio::test(flavor = "multi_thread")]
async fn a_local_action_runs_from_wherever_the_runner_would_find_it(
    #[case] uses: &str,
    #[case] dir: &str,
) {
    let repo = TestRepo::new().unwrap();
    let action = "name: x\nruns:\n  using: node24\n  main: main.js\n";
    let at =
        |file: &str| format!("{dir}/{file}").trim_start_matches('/').to_owned();
    repo.write_file(&at("action.yml"), action).unwrap();
    repo.write_file(&at("main.js"), "console.log('NODE ran');")
        .unwrap();
    let setup = SetupRecipe::from_local_action("act", uses, &[]).unwrap();
    let running = repo.start_setups(vec![setup], &["act"]);
    running.wait_for(&pick_caps(&["act"])).await.unwrap();
    assert_eq!(repo.printed_lines("NODE "), ["NODE ran"]);
}

#[rstest]
#[case::path_has_no_node("no-node")]
#[tokio::test(flavor = "multi_thread")]
async fn a_javascript_action_runs_on_the_given_node_whatever_path_holds(
    #[case] path_dir: &str,
) {
    let repo = TestRepo::new().unwrap();
    let action = "name: x\nruns:\n  using: node24\n  main: main.js\n";
    repo.write_file(".github/actions/act/action.yml", action)
        .unwrap();
    repo.write_file(".github/actions/act/main.js", "console.log('NODE ran');")
        .unwrap();
    let path = repo.dir.path().join(path_dir).display().to_string();
    let env = BaseEnv::from_iter([(String::from("PATH"), path)]);
    let contexts = SceneBuilder::from_repo(&repo)
        .with_env(env)
        .build_contexts()
        .unwrap();
    let setup =
        SetupRecipe::from_local_action("act", ".github/actions/act", &[])
            .unwrap();
    let running = TestRepo::start_setups_with(vec![setup], &["act"], contexts);
    running.wait_for(&pick_caps(&["act"])).await.unwrap();
    assert_eq!(repo.printed_lines("NODE "), ["NODE ran"]);
}

#[rstest]
#[case::node12("node12")]
#[case::node16("node16")]
#[case::node20("node20")]
#[case::node24("node24")]
#[case::any_letter_case("Node24")]
#[tokio::test(flavor = "multi_thread")]
async fn a_javascript_action_runs_on_every_node_the_runner_accepts(
    #[case] using: &str,
) {
    let repo = TestRepo::new().unwrap();
    let action = format!("name: x\nruns:\n  using: {using}\n  main: main.js\n");
    repo.write_file(".github/actions/act/action.yml", &action)
        .unwrap();
    repo.write_file(".github/actions/act/main.js", "console.log('NODE ran');")
        .unwrap();
    let setup =
        SetupRecipe::from_local_action("act", ".github/actions/act", &[])
            .unwrap();
    let running = repo.start_setups(vec![setup], &["act"]);
    running.wait_for(&pick_caps(&["act"])).await.unwrap();
    assert_eq!(repo.printed_lines("NODE "), ["NODE ran"]);
}
