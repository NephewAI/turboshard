//! A failing command exits 1 and prints its error, and SIGTERM stops a shard.

use rstest::rstest;

use super::helpers::binary_runner::{
    build_variable, github_variables, read_commands, run_binary,
};
use crate::helpers::binary_runner::sigterm::TerminationCase;

#[rstest]
#[case::a_word("held")]
#[case::a_sentence("held for review")]
fn a_failing_gate_exits_1_and_annotates(#[case] fail: &str) {
    let directory = tempfile::tempdir().unwrap();
    let mut vars = github_variables(directory.path());
    vars.extend([
        build_variable("INPUT_COMMAND", "gate"),
        build_variable("INPUT_FAIL", fail),
    ]);
    let output = run_binary(&vars).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1));
    let banner = format!("turboshard {} (turbo ", env!("CARGO_PKG_VERSION"));
    assert!(stderr.starts_with(&banner), "{stderr}");
    assert!(stderr.contains(fail));
    assert!(read_commands(&stderr).iter().any(|line| {
        line.contains(&format!("::error::the gate failed: {fail}"))
    }));
}

#[rstest]
#[case::an_unknown_command("nope")]
#[case::a_run_without_its_shard("run")]
fn an_unknown_command_or_a_run_without_its_shard_exits_1(
    #[case] command: &str,
) {
    let directory = tempfile::tempdir().unwrap();
    let mut vars = github_variables(directory.path());
    vars.push(build_variable("INPUT_COMMAND", command));
    let output = run_binary(&vars).unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.stdout.is_empty());
    let found = read_commands(&stderr);
    let first = found.first();
    assert!(
        first.is_some_and(|line| line.starts_with("::error::")),
        "{stderr}"
    );
}

#[test]
fn a_github_step_without_what_the_runner_sets_exits_1_naming_it() {
    let directory = tempfile::tempdir().unwrap();
    let all = github_variables(directory.path());
    for index in 1..all.len() {
        let mut vars = all.clone();
        let gone = vars.remove(index);
        let output = run_binary(&vars).unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert!(stderr.contains(&gone.0), "{stderr}");
    }
}

#[rstest]
#[case::without_a_command(&[])]
#[case::with_a_command(&[("INPUT_COMMAND", "gate")])]
fn a_run_outside_its_github_action_exits_1_saying_so(
    #[case] inputs: &[(&str, &str)],
) {
    let directory = tempfile::tempdir().unwrap();
    let mut vars = github_variables(directory.path());
    vars.retain(|(name, _)| name != "GITHUB_ACTIONS");
    vars.extend(
        inputs
            .iter()
            .map(|(name, value)| build_variable(name, *value)),
    );
    let output = run_binary(&vars).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr.contains("runs only as its GitHub action"),
        "{stderr}"
    );
}

#[rstest]
#[case::first_line(0, 1)]
#[case::third_line(2, 3)]
#[case::wide_gap(1, 2)]
fn a_plan_on_a_config_with_a_syntax_error_annotates_its_line_and_column(
    #[case] lines: usize,
    #[case] pad: usize,
) {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join(".github/turboshard.yml");
    std::fs::create_dir_all(directory.path().join(".github")).unwrap();
    let text = format!("{}k:{}@\n", "a: 1\n".repeat(lines), " ".repeat(pad));
    std::fs::write(config, text).unwrap();
    let mut vars = github_variables(directory.path());
    vars.retain(|(name, _)| name != "GITHUB_WORKSPACE");
    vars.extend([
        build_variable("GITHUB_WORKSPACE", directory.path().to_string_lossy()),
        build_variable("INPUT_COMMAND", "plan"),
    ]);
    let output = run_binary(&vars).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    let at = format!(
        "::error file=.github/turboshard.yml,line={},col={},",
        lines.saturating_add(1),
        pad.saturating_add(3)
    );
    assert!(stderr.contains(&at), "{stderr}");
}

#[rstest]
#[case::first_build(0, "build")]
#[case::first_test(0, "test")]
#[case::second_build(1, "build")]
#[case::second_test(1, "test")]
fn sigterm_to_a_shard_stops_its_task_processes_within_30_seconds(
    #[case] package: u8,
    #[case] script: &'static str,
) {
    let outcome = TerminationCase { package, script }.run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}
