//! Runs the binary the way a runner would.

use std::path::Path;
use std::process::{ExitStatus, Output};

use assert_cmd::cargo::cargo_bin_cmd;
use turboshard::environment::ProcessEnvironment;

/// What a GitHub step sets besides the runner's files.
const GITHUB: [(&str, &str); 17] = [
    ("GITHUB_ACTIONS", "true"),
    ("GITHUB_REPOSITORY", "nephewai/turboshard"),
    ("GITHUB_API_URL", "https://api.github.com"),
    ("GITHUB_SERVER_URL", "https://github.com"),
    ("GITHUB_RUN_ID", "45812345678"),
    ("GITHUB_RUN_ATTEMPT", "1"),
    (
        "GITHUB_WORKFLOW_REF",
        "o/r/.github/workflows/ci.yml@refs/heads/main",
    ),
    ("GITHUB_EVENT_NAME", "push"),
    ("GITHUB_EVENT_PATH", "/event.json"),
    ("GITHUB_SHA", "d4f8ba57"),
    ("GITHUB_REF", "refs/heads/main"),
    ("GITHUB_REF_NAME", "main"),
    ("GITHUB_WORKSPACE", "/work"),
    ("RUNNER_OS", "Linux"),
    ("RUNNER_ARCH", "X64"),
    ("RUNNER_TEMP", "/tmp"),
    ("RUNNER_TOOL_CACHE", "/tools"),
];

/// The variables of a GitHub step with the runner's files in a directory.
pub fn github_variables(directory: &Path) -> Vec<(String, String)> {
    let file = |name: &str| directory.join(name).to_string_lossy().into_owned();
    let files = ["OUTPUT", "STEP_SUMMARY", "ENV", "PATH", "STATE"];
    let files = files
        .iter()
        .map(|name| (format!("GITHUB_{name}"), file(&name.to_lowercase())));
    let fixed = GITHUB
        .iter()
        .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()));
    fixed.chain(files).collect()
}

/// Runs the binary with these variables and none else that it reads.
pub fn run_binary(vars: &[(String, String)]) -> Output {
    let mut command = cargo_bin_cmd!("turboshard");
    for name in ProcessEnvironment::variable_names() {
        command.env_remove(name);
    }
    command.envs(vars.iter().map(|(n, v)| (n, v)));
    command.output().unwrap_or_else(|error| Output {
        status: ExitStatus::default(),
        stdout: error.to_string().into_bytes(),
        stderr: vec![],
    })
}

/// Lines the runner would read as a command, outside any stopped block.
pub fn read_commands(text: &str) -> Vec<&str> {
    let lines = text.split(['\r', '\n']);
    let (found, _) =
        lines.fold((Vec::new(), None), |(mut found, open), line| {
            let trimmed = line.trim_start();
            let named = trimmed.strip_prefix("::");
            match (open, named) {
                (Some(token), Some(name))
                    if name.strip_suffix("::") == Some(token) =>
                {
                    (found, None)
                }
                (Some(token), _) => (found, Some(token)),
                (None, Some(name)) if name.starts_with("stop-commands::") => {
                    (found, name.strip_prefix("stop-commands::"))
                }
                (None, Some(_)) => {
                    found.push(line);
                    (found, None)
                }
                (None, None) => (found, None),
            }
        });
    found
}

/// An input or other variable as a pair.
pub fn make_variable(name: &str, value: impl Into<String>) -> (String, String) {
    (name.to_owned(), value.into())
}
