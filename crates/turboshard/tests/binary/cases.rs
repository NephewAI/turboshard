//! The binary end to end: exit codes, annotations, the banner and the runner's files.

mod support;

use bolero::{check, produce};

use self::support::{github, run, var};

#[test]
fn a_failing_gate_exits_1_and_annotates_on_github_and_stays_quiet_elsewhere() {
    let cases = (0..3u32, produce::<bool>());
    check!()
        .with_generator(cases)
        .exhaustive()
        .for_each(|(n, on_github)| {
            let directory = tempfile::tempdir()?;
            let mut vars = if *on_github {
                github(directory.path())
            } else {
                vec![]
            };
            vars.extend([
                var("INPUT_COMMAND", "gate"),
                var("INPUT_FAIL", format!("held-{n}")),
            ]);
            let output = run(&vars);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1));
            assert!(stderr.starts_with("turboshard 1.0.0 (turbo "), "{stderr}");
            assert!(stderr.contains(&format!("held-{n}")));
            assert_eq!(
                stdout
                    .contains(&format!("::error title=Gate failed::held-{n}")),
                *on_github
            );
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn an_unknown_command_exits_2_and_a_command_not_built_exits_70() {
    check!().with_generator(0..3u32).exhaustive().for_each(|n| {
        let directory = tempfile::tempdir()?;
        for (command, code) in
            [(format!("nope{n}"), 2), ("plan".to_owned(), 70)]
        {
            let mut vars = github(directory.path());
            vars.push(var("INPUT_COMMAND", command));
            let output = run(&vars);
            assert_eq!(output.status.code(), Some(code));
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(stdout.starts_with("::error::"), "{stdout}");
        }
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_github_step_without_what_the_runner_sets_exits_2_naming_it() {
    check!()
        .with_generator(1..22usize)
        .exhaustive()
        .for_each(|index| {
            let directory = tempfile::tempdir()?;
            let mut vars = github(directory.path());
            let gone = vars.remove(*index);
            let output = run(&vars);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(2));
            assert!(stderr.contains(&gone.0), "{stderr}");
            Ok::<(), std::io::Error>(())
        });
}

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
