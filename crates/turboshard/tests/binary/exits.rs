//! The binary's exit codes for gates, commands, variables and panics.

use bolero::{check, produce};

use super::support::{github, run, var};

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
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(2));
            assert!(stderr.contains(&gone.0), "{stderr}");
            let annotated = stdout.starts_with("::error::");
            assert_eq!(annotated, gone.0 != "GITHUB_ACTIONS", "{stdout}");
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn a_panic_is_reported_annotated_and_exits_70() {
    check!()
        .with_generator(produce::<bool>())
        .exhaustive()
        .for_each(|on_github| {
            let directory = tempfile::tempdir()?;
            let mut vars = if *on_github {
                github(directory.path())
            } else {
                vec![]
            };
            vars.extend([
                var("INPUT_COMMAND", "gate"),
                var("TURBOSHARD_TEST_FAULT", "panic"),
            ]);
            let output = run(&vars);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(70), "{stderr}");
            assert!(stderr.contains("radix is too high"));
            assert_eq!(stdout.starts_with("::error::"), *on_github, "{stdout}");
            Ok::<(), std::io::Error>(())
        });
}
