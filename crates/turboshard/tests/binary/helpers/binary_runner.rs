//! Runs the binary the way a runner would.

use std::io;
use std::path::Path;
use std::process::Output;

use assert_cmd::cargo::cargo_bin_cmd;

pub mod sigterm;

#[path = "../../../src/lib_tests/helpers/shared_mocks/step_variables.rs"]
mod step_variables;

/// Lists each variable that names a path in the step's directory, with the file
/// name under that directory. An empty name stands for the directory itself.
pub const PLACED: [(&str, &str); 6] = [
    ("GITHUB_OUTPUT", "output"),
    ("GITHUB_STEP_SUMMARY", "step_summary"),
    ("GITHUB_ENV", "env"),
    ("GITHUB_PATH", "path"),
    ("GITHUB_STATE", "state"),
    ("RUNNER_TEMP", ""),
];

/// Builds the variables of a GitHub step whose runner files live in a
/// directory.
pub fn github_variables(directory: &Path) -> Vec<(String, String)> {
    step_variables::GITHUB
        .iter()
        .map(|(name, value)| {
            let placed = PLACED.iter().find(|(var, _)| var == name);
            let value = placed.map_or_else(
                || (*value).to_owned(),
                |(_, file)| directory.join(file).to_string_lossy().into_owned(),
            );
            ((*name).to_owned(), value)
        })
        .collect()
}

/// Runs the binary with these variables and the path of the coverage profile.
pub fn run_binary(vars: &[(String, String)]) -> io::Result<Output> {
    let profile = option_env!("LLVM_PROFILE_FILE")
        .map(|path| ("LLVM_PROFILE_FILE", path));
    let mut command = cargo_bin_cmd!("turboshard");
    command
        .env_clear()
        .envs(vars.iter().map(|(n, v)| (n, v)))
        .envs(profile);
    command.output()
}

/// Returns the lines that the runner would read as a command, which are the
/// lines outside any stopped block.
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

/// Builds an input or other variable as a name and value pair.
pub fn make_variable(name: &str, value: impl Into<String>) -> (String, String) {
    (name.to_owned(), value.into())
}
