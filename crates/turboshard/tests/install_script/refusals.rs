//! What the script refuses, and the targets it supports.

use std::io;

use bolero::{check, produce};

use super::support::{SCRIPT, TURBOS, Tamper, case, pick};

#[test]
fn a_run_step_without_its_shard_is_refused_before_anything_is_fetched() {
    let commands = ["run", " run ", "gate", "plan", "install", ""];
    let shards = ["", " \n", "{}"];
    check!()
        .with_generator((0..commands.len(), 0..shards.len()))
        .exhaustive()
        .for_each(|(command, shard)| -> io::Result<()> {
            let (command, shard) =
                (pick(&commands, *command)?, pick(&shards, *shard)?);
            let case = case(0, Tamper::Nothing, Some(TURBOS[1]))?;
            let extra = [("INPUT_COMMAND", command), ("INPUT_SHARD", shard)];
            let output = case.run("Linux", "X64", &extra);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let refused = command.trim() == "run" && shard.trim().is_empty();
            assert_eq!(output.status.code(), Some(i32::from(refused)));
            assert_eq!(
                stdout.starts_with(
                    "::error title=turboshard::command: run needs the shard"
                ),
                refused,
                "{stdout}"
            );
            assert_eq!(case.seen().is_none(), refused);
            Ok(())
        });
}

#[test]
fn the_scripts_version_is_the_crates() {
    check!()
        .with_generator(produce::<bool>())
        .exhaustive()
        .for_each(|_| {
            let version = SCRIPT
                .lines()
                .find_map(|line| line.strip_prefix("VERSION="));
            assert_eq!(version, Some(env!("CARGO_PKG_VERSION")));
        });
}

#[test]
fn any_other_runner_gets_one_clean_error_line() {
    let odd = ["%", "a\nb", "100%0A", "x\r\ny", "", "::error::z"];
    check!()
        .with_generator((0..odd.len(), 0..odd.len()))
        .exhaustive()
        .for_each(|(o, a)| -> io::Result<()> {
            let case = case(0, Tamper::Nothing, Some(TURBOS[1]))?;
            let output = case.run(pick(&odd, *o)?, pick(&odd, *a)?, &[]);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(1));
            assert_eq!(stdout.lines().count(), 1, "{stdout}");
            assert!(stdout.starts_with(
                "::error title=turboshard::no turboshard build for "
            ));
            assert!(case.seen().is_none());
            Ok(())
        });
}

#[test]
fn the_supported_targets_are_exactly_linux_on_x64_and_arm64() {
    let systems = ["Linux", "macOS", "Windows"];
    let chips = ["X64", "ARM64", "ARM", "X86"];
    let cases = (0..systems.len(), 0..chips.len(), produce::<bool>());
    check!().with_generator(cases).exhaustive().for_each(
        |(o, a, _)| -> io::Result<()> {
            let (os, arch) = (pick(&systems, *o)?, pick(&chips, *a)?);
            let case = case(0, Tamper::Nothing, Some(TURBOS[1]))?;
            let output = case.run(os, arch, &[]);
            let supported = os == "Linux" && (arch == "X64" || arch == "ARM64");
            assert_eq!(output.status.code() == Some(0), supported);
            Ok(())
        },
    );
}
