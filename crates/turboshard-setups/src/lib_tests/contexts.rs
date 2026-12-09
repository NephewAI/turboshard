//! This module checks the contexts that setups read: the runner, the matrix,
//! the event and the identity of the run.

use std::collections::BTreeMap;
use std::path::PathBuf;

use bolero::check;
use rstest::rstest;
use secrecy::SecretString;

use super::helpers::{SceneBuilder, TestRepo, pick_caps};
use crate::{
    BaseEnv, RunContext, RunNumber, RunnerArch, RunnerContext, RunnerDebug,
    RunnerOs, SetupContexts, SetupRecipe,
};

#[rstest]
#[tokio::test(flavor = "multi_thread")]
async fn the_runner_context_spells_the_system_and_the_architecture(
    #[values(
        (RunnerOs::Linux, "Linux"),
        (RunnerOs::Windows, "Windows"),
        (RunnerOs::MacOs, "macOS")
    )]
    os: (RunnerOs, &str),
    #[values(
        (RunnerArch::X86, "X86"),
        (RunnerArch::X64, "X64"),
        (RunnerArch::Arm, "ARM"),
        (RunnerArch::Arm64, "ARM64")
    )]
    arch: (RunnerArch, &str),
) {
    let repo = TestRepo::new().unwrap();
    let yaml = concat!(
        "- shell: bash\n  run: echo \"RUNNER ${{ runner.os }} ",
        "${{ runner.arch }}\"\n"
    );
    let scene = SceneBuilder::from_repo(&repo).with_runner(os.0, arch.0, true);
    let setups = vec![SetupRecipe::from_steps_yaml("r", yaml)];
    let contexts = scene.build_contexts().unwrap();
    let running = TestRepo::start_setups_with(setups, &["r"], contexts);
    running.wait_for(&pick_caps(&["r"])).await.unwrap();
    let printed = repo.printed_lines("RUNNER ");
    assert_eq!(printed, [format!("RUNNER {} {}", os.1, arch.1)]);
}

#[test]
fn a_runner_value_parses_back_from_how_it_prints() {
    check!()
        .with_type::<(RunnerOs, RunnerArch)>()
        .for_each(|(os, arch)| {
            assert_eq!(os.to_string().parse::<RunnerOs>().ok(), Some(*os));
            assert_eq!(
                arch.to_string().parse::<RunnerArch>().ok(),
                Some(*arch)
            );
        });
}

#[test]
fn text_is_a_runner_value_only_when_it_prints_back_as_itself() {
    check!().with_type::<String>().for_each(|text| {
        let os = text.parse::<RunnerOs>().ok().map(|os| os.to_string());
        let arch = text.parse::<RunnerArch>().ok().map(|arch| arch.to_string());
        assert!(os.is_none_or(|spelled| spelled == *text));
        assert!(arch.is_none_or(|spelled| spelled == *text));
    });
}

#[test]
fn a_matrix_entry_is_json_exactly_when_it_has_no_keys_of_bytes() {
    check!()
        .with_type::<BTreeMap<Vec<u8>, u8>>()
        .for_each(|entry| {
            let runner = RunnerContext {
                os: None,
                arch: None,
                temp: None,
                tool_cache: None,
                name: None,
                debug: RunnerDebug::Off,
            };
            let made = SetupContexts::new(
                RunContext::default(),
                runner,
                BaseEnv::default(),
                entry,
                (PathBuf::new(), PathBuf::new()),
            );
            assert_eq!(made.is_ok(), entry.is_empty());
            if let Err(error) = made {
                assert!(error.to_string().contains("isn't JSON"));
            }
        });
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
