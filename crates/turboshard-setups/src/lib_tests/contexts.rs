//! This module checks the contexts that setups read: the runner, the matrix,
//! the event and the identity of the run.

use rstest::rstest;
use secrecy::SecretString;

use super::helpers::{SceneBuilder, TestRepo, pick_caps};
use crate::{RunNumber, SetupRecipe};

#[rstest]
#[tokio::test(flavor = "multi_thread")]
async fn the_runner_context_passes_the_system_and_the_architecture_through(
    #[values("Linux", "Windows", "macOS", "Plan 9")] os: &str,
    #[values("X86", "X64", "ARM", "ARM64", "RISCV")] arch: &str,
) {
    let repo = TestRepo::new().unwrap();
    let yaml = concat!(
        "- shell: bash\n  run: echo \"RUNNER ${{ runner.os }} ",
        "${{ runner.arch }}\"\n"
    );
    let scene = SceneBuilder::from_repo(&repo).with_runner(os, arch, true);
    let setups = vec![SetupRecipe::from_steps_yaml("r", yaml)];
    let contexts = scene.build_contexts().unwrap();
    let running = TestRepo::start_setups_with(setups, &["r"], contexts);
    running.wait_for(&pick_caps(&["r"])).await.unwrap();
    let printed = repo.printed_lines("RUNNER ");
    assert_eq!(printed, [format!("RUNNER {os} {arch}")]);
}

#[rstest]
#[case::run_step(None)]
#[case::node_action(Some("name: x\nruns:\n  using: node24\n  main: x.js\n"))]
#[tokio::test(flavor = "multi_thread")]
async fn a_step_without_a_runner_temp_says_so(#[case] action: Option<&str>) {
    let repo = TestRepo::new().unwrap();
    let setup = match action {
        Some(action) => {
            repo.write_file(".github/actions/x/action.yml", action)
                .unwrap();
            SetupRecipe::from_local_action("x", ".github/actions/x", &[])
                .unwrap()
        }
        None => SetupRecipe::from_steps_yaml("x", "- run: \"true\"\n"),
    };
    let mut contexts = SceneBuilder::from_repo(&repo).build_contexts().unwrap();
    contexts.runner.temp = None;
    let running = TestRepo::start_setups_with(vec![setup], &["x"], contexts);
    let waited = running.wait_for(&pick_caps(&["x"])).await;
    let reason = waited.unwrap_err().reason;
    assert!(reason.contains("RUNNER_TEMP isn't set"), "{reason}");
}

#[rstest]
#[case::object(b"{\"a\": 1}", true)]
#[case::empty_object(b"{}", true)]
#[case::scalar(b"42", true)]
#[case::null(b"null", true)]
#[case::string(b"\"text\"", true)]
#[case::array(b"[1, 2]", true)]
#[case::empty_file(b"", false)]
#[case::not_json(b"event", false)]
#[case::truncated(b"{\"a\": ", false)]
#[case::invalid_utf8(b"\xff\xfe{}", false)]
fn an_event_file_is_read_exactly_when_it_holds_json(
    #[case] bytes: &[u8],
    #[case] read: bool,
) {
    let repo = TestRepo::new().unwrap();
    let path = repo.work_dir().join("event.json");
    std::fs::write(&path, bytes).unwrap();
    let made = SceneBuilder::from_repo(&repo)
        .with_event(path)
        .build_contexts();
    assert_eq!(made.is_ok(), read);
    if let Err(error) = made {
        assert!(error.to_string().contains("the event file"));
    }
}

#[rstest]
#[case::on("on", "CTX linux on", "")]
#[case::off("off", "CTX linux off", "NOT-ON")]
#[tokio::test(flavor = "multi_thread")]
async fn the_needs_and_vars_contexts_read_what_the_run_passes(
    #[case] runs_on: &str,
    #[case] printed: &str,
    #[case] conditional: &str,
) {
    let repo = TestRepo::new().unwrap();
    let steps = concat!(
        "- shell: bash\n  run: >-\n    echo \"CTX ",
        "${{ needs.plan.outputs.os }} ",
        "${{ vars.RUNS_ON }}${{ vars.MISSING }}\"\n",
        "- shell: bash\n  if: vars.RUNS_ON != 'on'\n  run: echo NOT-ON\n"
    );
    let scene = SceneBuilder::from_repo(&repo)
        .with_needs(serde_json::json!({"plan": {"outputs": {"os": "linux"}}}))
        .with_vars(serde_json::json!({ "RUNS_ON": runs_on }));
    let setups = vec![SetupRecipe::from_steps_yaml("n", steps)];
    let contexts = scene.build_contexts().unwrap();
    let running = TestRepo::start_setups_with(setups, &["n"], contexts);
    running.wait_for(&pick_caps(&["n"])).await.unwrap();
    assert_eq!(repo.printed_lines("CTX "), [printed]);
    assert_eq!(repo.printed_lines("NOT-ON").concat(), conditional);
}

const WORDS: [&str; 6] = ["octo", "mona", "lisa", "build", "ci", "main"];

const IDENTITY_STEP: &str = concat!(
    "- shell: bash\n  env:\n",
    "    OWNER: ${{ github.repository_owner }}\n",
    "    ACTOR: ${{ github.actor }}\n",
    "    TRIGGER: ${{ github.triggering_actor }}\n",
    "    JOB: ${{ github.job }}\n",
    "    WORKFLOW: ${{ github.workflow }}\n",
    "    BASE: ${{ github.base_ref }}\n",
    "    TOKEN: ${{ github.token }}\n",
    "    NUMBER: ${{ github.run_number }}\n",
    "    ACTION: ${{ github.action }}\n",
    "  run: |\n",
    "    for name in OWNER ACTOR TRIGGER JOB WORKFLOW BASE TOKEN NUMBER ",
    "ACTION\n",
    "    do echo \"IDENT $name=${!name}\"; done\n"
);

#[rstest]
#[case::with_token(Some("tok3n"), 7)]
#[case::without_token(None, 7)]
#[case::first_run(Some("tok3n"), 0)]
#[case::last_run_number(None, u64::MAX)]
#[tokio::test(flavor = "multi_thread")]
async fn the_github_context_carries_the_runs_identity_and_a_masked_token(
    #[case] token: Option<&str>,
    #[case] number: u64,
) {
    let repo = TestRepo::new().unwrap();
    let [owner, actor, trigger, job, workflow, base] = WORDS.map(String::from);
    let mut scene = SceneBuilder::from_repo(&repo).with_run(|run| {
        run.repository_owner = Some(owner);
        run.actor = Some(actor);
        run.triggering_actor = Some(trigger);
        run.job = Some(job);
        run.workflow = Some(workflow);
        run.base_ref = Some(base);
        run.run_number = Some(RunNumber(number));
    });
    if let Some(token) = token {
        scene = scene.with_token(SecretString::from(token));
    }
    let setups = vec![SetupRecipe::from_steps_yaml("i", IDENTITY_STEP)];
    let contexts = scene.build_contexts().unwrap();
    let running = TestRepo::start_setups_with(setups, &["i"], contexts);
    running.wait_for(&pick_caps(&["i"])).await.unwrap();
    let printed = repo.printed_output();
    let lines: Vec<&str> = printed.lines().collect();
    let [owner, actor, trigger, job, workflow, base] = WORDS;
    let shown = token.unwrap_or("");
    let want = [
        format!("IDENT OWNER={owner}"),
        format!("IDENT ACTOR={actor}"),
        format!("IDENT TRIGGER={trigger}"),
        format!("IDENT JOB={job}"),
        format!("IDENT WORKFLOW={workflow}"),
        format!("IDENT BASE={base}"),
        format!("IDENT TOKEN={shown}"),
        format!("IDENT NUMBER={number}"),
        "IDENT ACTION=".to_owned(),
    ];
    for line in &want {
        assert!(lines.contains(&line.as_str()), "{line}");
    }
    let masks = |line: &&str| {
        token.is_some_and(|t| line.strip_prefix("::add-mask::") == Some(t))
    };
    let mask = lines.iter().position(masks);
    let echoed = lines.iter().position(|l| l.starts_with("IDENT TOKEN="));
    assert_eq!(mask.is_some(), token.is_some());
    if let (Some(mask), Some(echoed)) = (mask, echoed) {
        assert!(mask < echoed);
    }
}
