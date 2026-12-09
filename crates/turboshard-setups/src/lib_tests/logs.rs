//! This module checks what setups write to the log and to the real step
//! summary, and what their debug output shows.

use std::io;

use rstest::rstest;

use super::helpers::{SceneBuilder, TestRepo, pick_caps};
use crate::{BaseEnv, LogSink, SetupRecipe};

#[rstest]
#[case::plain("# Title\n\nbody\n")]
#[case::empty("")]
#[case::no_final_newline("no newline at the end")]
#[case::blank_edges("\n\n  indented  \n\n")]
#[case::unicode("héllo \u{1F980} \u{2028} 日本語\n")]
#[case::crlf("one\r\ntwo\r\n")]
#[case::looks_like_a_command("::group::x\n::add-mask::y\n")]
#[tokio::test(flavor = "multi_thread")]
async fn a_steps_summary_is_appended_to_the_real_one_unchanged(
    #[case] text: &str,
) {
    let repo = TestRepo::new().unwrap();
    repo.write_file("text.md", text).unwrap();
    let real = repo.dir.path().join("summary.md");
    let steps = concat!(
        "- shell: bash\n  run: cat text.md >> \"$GITHUB_STEP_SUMMARY\"\n",
        "- shell: bash\n  run: true\n"
    );
    for path in [real.clone(), repo.work_dir()] {
        let contexts = SceneBuilder::from_repo(&repo)
            .build_contexts()
            .unwrap()
            .with_summary(path);
        let setups = vec![SetupRecipe::from_steps_yaml("s", steps)];
        let running = TestRepo::start_setups_with(setups, &["s"], contexts);
        running.wait_for(&pick_caps(&["s"])).await.unwrap();
        let summary =
            tokio::fs::read_to_string(&real).await.unwrap_or_default();
        assert_eq!(summary, text);
    }
}

#[rstest]
#[case::plain("build")]
#[case::digits("a1b2")]
#[case::unicode("héllo")]
#[case::spaces("two words")]
#[case::empty("")]
#[tokio::test(flavor = "multi_thread")]
async fn a_group_a_step_prints_is_printed_plain_inside_the_setups_group(
    #[case] title: &str,
) {
    let repo = TestRepo::new().unwrap();
    let text = format!("::group::{title}\nbody {title}\n::endgroup::");
    repo.write_file("out.txt", &text).unwrap();
    let steps = "- shell: bash\n  run: cat out.txt\n";
    let setup = SetupRecipe::from_steps_yaml("g", steps);
    repo.run_ready(vec![setup], &["g"]).await;
    let printed = repo.printed_output();
    let lines: Vec<&str> = printed.lines().collect();
    let count =
        |prefix: &str| lines.iter().filter(|l| l.starts_with(prefix)).count();
    assert_eq!(count("::group::"), 1);
    assert_eq!(count("::endgroup::"), 1);
    assert!(lines.contains(&title));
    assert!(lines.contains(&format!("body {title}").as_str()));
}

#[rstest]
#[case::none(&[], "BaseEnv(0 variables)")]
#[case::one(&[("A", "1")], "BaseEnv(1 variables)")]
#[case::same_name_twice(&[("A", "1"), ("A", "2")], "BaseEnv(1 variables)")]
#[case::secret_hidden(&[("KEY", "hunter2"), ("B", "")], "BaseEnv(2 variables)")]
#[tokio::test(flavor = "multi_thread")]
async fn debug_output_counts_the_variables_and_names_the_types(
    #[case] vars: &[(&str, &str)],
    #[case] shown: &str,
) {
    let env: BaseEnv = vars
        .iter()
        .map(|(k, v)| (String::from(*k), String::from(*v)))
        .collect();
    assert_eq!(format!("{env:?}"), shown);
    assert_eq!(format!("{:?}", LogSink::from(io::stdout())), "LogSink");
    let repo = TestRepo::new().unwrap();
    let contexts = SceneBuilder::from_repo(&repo).build_contexts().unwrap();
    assert!(format!("{contexts:?}").contains("SetupContexts"));
    let running = TestRepo::start_setups_with(Vec::new(), &[], contexts);
    assert!(format!("{running:?}").contains("order"));
}
