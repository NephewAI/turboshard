//! Whose read of a package manifest counts as the script runner's own.

use rstest::rstest;

use super::helpers::{TracedRepository, TracedRun};
use crate::trace::Hazard;

/// The variable that turns off pnpm's check of the installed packages.
const VERIFY: &str = "pnpm_config_verify_deps_before_run";

/// Runs `script` as the program `name` of a repository with two manifests and
/// a shell called `pnpm-native`.
fn run_program(name: &str, script: &str, verify: Option<&str>) -> TracedRun {
    let script = format!("#!/bin/sh\n{script}\n");
    let files = [
        ("package.json", "{}\n"),
        ("pkg/package.json", "{}\n"),
        (name, script.as_str()),
    ];
    let repository = TracedRepository::open(&files, &["package.json"]);
    repository.make_executable(name);
    let shell = std::process::Command::new("sh")
        .args(["-c", "cp \"$(command -v sh)\" pnpm-native"])
        .current_dir(repository.root())
        .status();
    assert!(shell.unwrap().success());
    let program = repository.root().join(name);
    let mut command = repository.watch_command(program.to_str().unwrap(), &[]);
    if let Some(verify) = verify {
        command.env(VERIFY, verify);
    }
    let output = std::process::Command::from(command).output().unwrap();
    assert!(output.status.success());
    repository.finish_run(&output)
}

#[rstest]
#[case::by_pnpm("read -r x < package.json", true, false)]
#[case::by_the_interpreter_that_starts_pnpm(
    "exec sh -c 'read -r x < package.json'",
    true,
    false
)]
#[case::by_the_script("cat package.json", false, true)]
#[case::by_both("read -r x < package.json; cat package.json", true, true)]
#[case::by_a_launcher_and_the_pnpm_it_starts(
    "read -r x < package.json
    exec sh -c 'exec \"$@\"' pnpm ./pnpm-native -c 'read -r x < package.json'",
    true,
    false
)]
#[case::by_a_script_that_a_launcher_starts(
    "read -r x < pkg/package.json
    exec sh -c 'read -r x < package.json'",
    false,
    true
)]
#[case::by_a_script_that_pnpm_starts_in_its_place(
    "read -r x < pkg/package.json
    export SCRIPT='read -r x < package.json'
    exec ./pnpm-native -c \
    'exec sh -c \"exec ./pnpm-native -c \\\"$SCRIPT\\\"\"'",
    false,
    true
)]
#[case::by_nobody("read -r x < pkg/package.json", false, false)]
fn the_root_manifest_is_read(
    #[case] script: &str,
    #[case] by_runner: bool,
    #[case] by_task: bool,
) {
    let run = run_program("pnpm", script, Some("false"));
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert_eq!(run.recorded.trace.runner_manifest.is_some(), by_runner);
    assert_eq!(run.has_read("package.json"), by_task);
}

#[rstest]
#[case::of_another_program("yarn", Some("false"))]
#[case::of_a_pnpm_that_checks_the_installed_packages("pnpm", Some("error"))]
#[case::of_a_pnpm_that_may_check_them("pnpm", None)]
fn every_read_counts(#[case] name: &str, #[case] verify: Option<&str>) {
    let run = run_program(name, "read -r x < package.json", verify);
    assert_eq!(run.recorded.trace.runner_manifest, None);
    assert!(run.has_read("package.json"));
}

#[test]
fn a_package_manifest_that_pnpm_reads_is_an_input() {
    let script = "read -r x < pkg/package.json";
    let run = run_program("pnpm", script, Some("false"));
    assert_eq!(run.recorded.trace.runner_manifest, None);
    assert!(run.has_read("pkg/package.json"));
}
