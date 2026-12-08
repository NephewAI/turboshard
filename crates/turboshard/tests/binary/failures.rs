//! A failing command exits 1 and prints its error.

use bolero::{check, produce};

use super::helpers::binary_runner::{
    build_variable, github_variables, read_commands, run_binary,
};

#[test]
fn a_failing_gate_exits_1_and_annotates() {
    check!().with_generator(0..3u32).exhaustive().for_each(|n| {
        let directory = tempfile::tempdir()?;
        let mut vars = github_variables(directory.path());
        vars.extend([
            build_variable("INPUT_COMMAND", "gate"),
            build_variable("INPUT_FAIL", format!("held-{n}")),
        ]);
        let output = run_binary(&vars)?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1));
        assert!(stderr.starts_with("turboshard 1.0.0 (turbo "), "{stderr}");
        assert!(stderr.contains(&format!("held-{n}")));
        assert!(read_commands(&stderr).iter().any(|line| {
            line.contains(&format!("::error::the gate failed: held-{n}"))
        }));
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn an_unknown_command_or_a_run_without_its_shard_exits_1() {
    check!().with_generator(0..3u32).exhaustive().for_each(|n| {
        let directory = tempfile::tempdir()?;
        for command in [format!("nope{n}"), "run".to_owned()] {
            let mut vars = github_variables(directory.path());
            vars.push(build_variable("INPUT_COMMAND", command));
            let output = run_binary(&vars)?;
            assert_eq!(output.status.code(), Some(1));
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.stdout.is_empty());
            let found = read_commands(&stderr);
            assert!(
                found
                    .first()
                    .is_some_and(|line| line.starts_with("::error::")),
                "{stderr}"
            );
        }
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_github_step_without_what_the_runner_sets_exits_1_naming_it() {
    check!()
        .with_generator(1..22usize)
        .exhaustive()
        .for_each(|index| {
            let directory = tempfile::tempdir()?;
            let mut vars = github_variables(directory.path());
            let gone = vars.remove(*index);
            let output = run_binary(&vars)?;
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1));
            assert!(stderr.contains(&gone.0), "{stderr}");
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn a_run_outside_its_github_action_exits_1_saying_so() {
    check!()
        .with_generator(produce::<bool>())
        .exhaustive()
        .for_each(|with_command| {
            let directory = tempfile::tempdir()?;
            let mut vars = github_variables(directory.path());
            vars.retain(|(name, _)| name != "GITHUB_ACTIONS");
            vars.extend(
                with_command.then(|| build_variable("INPUT_COMMAND", "gate")),
            );
            let output = run_binary(&vars)?;
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1));
            assert!(
                stderr.contains("runs only as its GitHub action"),
                "{stderr}"
            );
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn a_plan_on_a_config_with_a_syntax_error_annotates_its_line_and_column() {
    check!()
        .with_generator((0..3usize, 1..4usize))
        .exhaustive()
        .for_each(|(lines, pad)| {
            let directory = tempfile::tempdir()?;
            let config = directory.path().join(".github/turboshard.yml");
            std::fs::create_dir_all(directory.path().join(".github"))?;
            let text =
                format!("{}k:{}@\n", "a: 1\n".repeat(*lines), " ".repeat(*pad));
            std::fs::write(config, text)?;
            let mut vars = github_variables(directory.path());
            vars.retain(|(name, _)| name != "GITHUB_WORKSPACE");
            vars.extend([
                build_variable(
                    "GITHUB_WORKSPACE",
                    directory.path().to_string_lossy(),
                ),
                build_variable("INPUT_COMMAND", "plan"),
            ]);
            let output = run_binary(&vars)?;
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{stderr}");
            let at = format!(
                "::error file=.github/turboshard.yml,line={},col={},",
                lines.saturating_add(1),
                pad.saturating_add(3)
            );
            assert!(stderr.contains(&at), "{stderr}");
            Ok::<(), std::io::Error>(())
        });
}
