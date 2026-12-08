//! What the binary writes: the path it installs, hostile text, and colour.

use bolero::{check, produce};

use super::helpers::binary_runner::{
    build_variable, github_variables, read_commands, run_binary,
};

#[test]
fn install_puts_the_binary_on_the_path_and_outputs_where_it_is() {
    check!()
        .with_generator(produce::<bool>())
        .exhaustive()
        .for_each(|debug| {
            let directory = tempfile::tempdir()?;
            let mut vars = github_variables(directory.path());
            vars.push(build_variable("INPUT_COMMAND", "install"));
            vars.extend(debug.then(|| build_variable("RUNNER_DEBUG", "1")));
            assert_eq!(run_binary(&vars)?.status.code(), Some(0));
            let outputs =
                std::fs::read_to_string(directory.path().join("output"))?;
            let path = std::fs::read_to_string(directory.path().join("path"))?;
            let binary = assert_cmd::cargo::cargo_bin!("turboshard");
            let dir = binary.parent().map(|d| d.to_string_lossy().into_owned());
            assert!(
                outputs.contains(&binary.to_string_lossy().into_owned()),
                "{outputs}"
            );
            assert_eq!(Some(path.trim().to_owned()), dir);
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn nothing_a_user_controls_makes_a_line_of_stdout_or_stderr_a_command() {
    check!()
        .with_type::<String>()
        .with_iterations(48)
        .for_each(|text| {
            let directory = tempfile::tempdir()?;
            let mut vars = github_variables(directory.path());
            let text = text.clone().replace('\0', "");
            let hostile = format!("{text}\n::error::injected from stderr");
            vars.extend([
                build_variable("INPUT_COMMAND", "gate"),
                build_variable("INPUT_FAIL", hostile),
            ]);
            let output = run_binary(&vars)?;
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty());
            let ours = read_commands(&stderr);
            assert_eq!(ours.len(), 1, "{stderr}");
            assert!(ours.iter().all(|line| line.starts_with("::error::")));
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn a_hostile_command_name_reaches_stderr_without_starting_a_command() {
    check!()
        .with_type::<String>()
        .with_iterations(48)
        .for_each(|text| {
            let directory = tempfile::tempdir()?;
            let mut vars = github_variables(directory.path());
            let name = text.clone().replace('\0', "");
            let hostile = format!("{name}\n::error::injected from the report");
            vars.push(build_variable("INPUT_COMMAND", hostile));
            let output = run_binary(&vars)?;
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty());
            assert_eq!(read_commands(&stderr).len(), 1, "{stderr}");
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn colour_is_on_unless_no_color_asks_for_plain_text() {
    check!()
        .with_generator(produce::<bool>())
        .exhaustive()
        .for_each(|no_color| {
            let directory = tempfile::tempdir()?;
            let mut vars = github_variables(directory.path());
            vars.extend(no_color.then(|| build_variable("NO_COLOR", "1")));
            let gate = [
                build_variable("INPUT_COMMAND", "gate"),
                build_variable("INPUT_FAIL", "held"),
            ];
            let unknown = [build_variable("INPUT_COMMAND", "nope")];
            for inputs in [gate.to_vec(), unknown.to_vec()] {
                let mut vars = vars.clone();
                vars.extend(inputs);
                let output = run_binary(&vars)?;
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert_eq!(stderr.contains('\u{1b}'), !*no_color, "{stderr:?}");
            }
            Ok::<(), std::io::Error>(())
        });
}
