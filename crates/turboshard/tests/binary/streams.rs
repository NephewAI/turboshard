//! What the binary writes: the path it installs, hostile text, and colour.

use bolero::{check, produce};
use turboshard::actions::protocol::Message;

use super::support::{commands, github, run, var};

#[test]
fn install_puts_the_binary_on_the_path_and_outputs_where_it_is() {
    check!()
        .with_generator(produce::<bool>())
        .exhaustive()
        .for_each(|debug| {
            let directory = tempfile::tempdir()?;
            let mut vars = github(directory.path());
            vars.push(var("INPUT_COMMAND", "install"));
            vars.extend(debug.then(|| var("RUNNER_DEBUG", "1")));
            assert_eq!(run(&vars).status.code(), Some(0));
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
        .with_type::<(Message, bool)>()
        .with_iterations(48)
        .for_each(|(text, on_github)| {
            let directory = tempfile::tempdir()?;
            let mut vars = if *on_github {
                github(directory.path())
            } else {
                vec![]
            };
            let text = text.to_string().replace('\0', "");
            let hostile = format!("{text}\n::error::injected from stderr");
            vars.extend([
                var("INPUT_COMMAND", "gate"),
                var("INPUT_FAIL", hostile),
            ]);
            let output = run(&vars);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(1));
            assert!(commands(&stderr).is_empty(), "{stderr}");
            let ours = commands(&stdout);
            assert_eq!(ours.len(), usize::from(*on_github), "{stdout}");
            assert!(ours.iter().all(|line| line.starts_with("::error::")));
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn a_hostile_command_name_reaches_stderr_without_starting_a_command() {
    check!()
        .with_type::<Message>()
        .with_iterations(48)
        .for_each(|text| {
            let directory = tempfile::tempdir()?;
            let mut vars = github(directory.path());
            let name = text.to_string().replace('\0', "");
            let hostile = format!("{name}\n::error::injected from the report");
            vars.push(var("INPUT_COMMAND", hostile));
            let output = run(&vars);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(1));
            assert!(commands(&stderr).is_empty(), "{stderr}");
            assert_eq!(commands(&stdout).len(), 1, "{stdout}");
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn colour_is_on_for_github_unless_no_color_and_off_when_stderr_is_a_pipe() {
    check!()
        .with_generator((produce::<bool>(), produce::<bool>()))
        .exhaustive()
        .for_each(|(on_github, no_color)| {
            let directory = tempfile::tempdir()?;
            let mut vars = if *on_github {
                github(directory.path())
            } else {
                vec![]
            };
            vars.extend(no_color.then(|| var("NO_COLOR", "1")));
            let gate =
                [var("INPUT_COMMAND", "gate"), var("INPUT_FAIL", "held")];
            let unknown = [var("INPUT_COMMAND", "nope")];
            for inputs in [gate.to_vec(), unknown.to_vec()] {
                let mut vars = vars.clone();
                vars.extend(inputs);
                let output = run(&vars);
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert_eq!(
                    stderr.contains('\u{1b}'),
                    *on_github && !*no_color,
                    "{stderr:?}"
                );
            }
            Ok::<(), std::io::Error>(())
        });
}
