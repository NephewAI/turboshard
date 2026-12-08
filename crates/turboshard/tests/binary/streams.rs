//! What the binary writes: the path it installs, hostile text, and colour.

use rstest::rstest;

use super::helpers::binary_runner::{
    build_variable, github_variables, read_commands, run_binary,
};

/// Texts that try to start a runner command, with any NUL removed since a
/// variable cannot hold one.
const HOSTILE: [&str; 6] = [
    "",
    "plain text",
    "::error::forged",
    "two\nlines",
    "carriage\r::warning::return",
    "\u{1b}[31mred",
];

#[rstest]
#[case::quiet(&[])]
#[case::debug(&[("RUNNER_DEBUG", "1")])]
fn install_puts_the_binary_on_the_path_and_outputs_where_it_is(
    #[case] extra: &[(&str, &str)],
) {
    let directory = tempfile::tempdir().unwrap();
    let mut vars = github_variables(directory.path());
    vars.push(build_variable("INPUT_COMMAND", "install"));
    vars.extend(
        extra
            .iter()
            .map(|(name, value)| build_variable(name, *value)),
    );
    assert_eq!(run_binary(&vars).unwrap().status.code(), Some(0));
    let outputs =
        std::fs::read_to_string(directory.path().join("output")).unwrap();
    let path = std::fs::read_to_string(directory.path().join("path")).unwrap();
    let binary = assert_cmd::cargo::cargo_bin!("turboshard");
    let dir = binary.parent().map(|d| d.to_string_lossy().into_owned());
    assert!(
        outputs.contains(&binary.to_string_lossy().into_owned()),
        "{outputs}"
    );
    assert_eq!(Some(path.trim().to_owned()), dir);
}

#[test]
fn nothing_a_user_controls_makes_a_line_of_stdout_or_stderr_a_command() {
    for text in HOSTILE {
        let directory = tempfile::tempdir().unwrap();
        let mut vars = github_variables(directory.path());
        let hostile = format!("{text}\n::error::injected from stderr");
        vars.extend([
            build_variable("INPUT_COMMAND", "gate"),
            build_variable("INPUT_FAIL", hostile),
        ]);
        let output = run_binary(&vars).unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let ours = read_commands(&stderr);
        assert_eq!(ours.len(), 1, "{stderr}");
        assert!(ours.iter().all(|line| line.starts_with("::error::")));
    }
}

#[test]
fn a_hostile_command_name_reaches_stderr_without_starting_a_command() {
    for text in HOSTILE {
        let directory = tempfile::tempdir().unwrap();
        let mut vars = github_variables(directory.path());
        let hostile = format!("{text}\n::error::injected from the report");
        vars.push(build_variable("INPUT_COMMAND", hostile));
        let output = run_binary(&vars).unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(read_commands(&stderr).len(), 1, "{stderr}");
    }
}

#[rstest]
#[case::color_by_default(&[], true)]
#[case::plain_when_asked(&[("NO_COLOR", "1")], false)]
fn colour_is_on_unless_no_color_asks_for_plain_text(
    #[case] extra: &[(&str, &str)],
    #[case] colored: bool,
) {
    let gate = [("INPUT_COMMAND", "gate"), ("INPUT_FAIL", "held")];
    let unknown = [("INPUT_COMMAND", "nope")];
    for inputs in [&gate[..], &unknown[..]] {
        let directory = tempfile::tempdir().unwrap();
        let mut vars = github_variables(directory.path());
        let given = extra.iter().chain(inputs);
        vars.extend(given.map(|(name, value)| build_variable(name, *value)));
        let output = run_binary(&vars).unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(stderr.contains('\u{1b}'), colored, "{stderr:?}");
    }
}
