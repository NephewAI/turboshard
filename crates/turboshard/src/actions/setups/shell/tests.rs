//! Properties of the shells a step names.

use std::path::PathBuf;

use bolero::check;

use super::Shell;

/// A shell the runner knows by name: its program and script extension.
struct Known {
    /// What `shell:` says.
    name: &'static str,
    /// The program that runs the script.
    program: &'static str,
    /// The script file's extension.
    extension: &'static str,
}

/// Each shell the runner knows by name.
const KNOWN: [Known; 7] = [
    Known {
        name: "",
        program: "bash",
        extension: "sh",
    },
    Known {
        name: "bash",
        program: "bash",
        extension: "sh",
    },
    Known {
        name: "sh",
        program: "sh",
        extension: "sh",
    },
    Known {
        name: "pwsh",
        program: "pwsh",
        extension: "ps1",
    },
    Known {
        name: "powershell",
        program: "powershell",
        extension: "ps1",
    },
    Known {
        name: "python",
        program: "python",
        extension: "py",
    },
    Known {
        name: "cmd",
        program: "cmd",
        extension: "cmd",
    },
];

#[test]
fn a_known_shell_runs_its_program_over_the_script_with_its_extension() {
    check!()
        .with_generator(0..KNOWN.len())
        .exhaustive()
        .for_each(|at| {
            let Some(known) = KNOWN.get(*at) else {
                return;
            };
            let Ok(shell) = known.name.parse::<Shell>();
            let argv = shell.argv(&PathBuf::from("/w/step.sh"));
            assert_eq!(argv.first().map(String::as_str), Some(known.program));
            assert!(argv.iter().any(|word| word.contains("/w/step.sh")));
            assert_eq!(shell.extension(), known.extension);
        });
}

#[test]
fn any_other_shell_is_a_template_that_gets_the_script_in_place_of_zero() {
    check!()
        .with_type::<(String, u32)>()
        .for_each(|(text, number)| {
            let trimmed = text.trim();
            if KNOWN.iter().any(|known| known.name == trimmed) {
                return;
            }
            let Ok(shell) = text.parse::<Shell>();
            assert_eq!(shell, Shell::Custom(trimmed.to_owned()));
            let file = format!("/w/step-{number}.sh");
            let argv = shell.argv(&PathBuf::from(&file));
            let words = trimmed.split_whitespace().count();
            let spliced = trimmed.contains("{0}");
            let expected = words.saturating_add(usize::from(!spliced));
            assert_eq!(argv.len(), expected);
            assert!(argv.iter().any(|word| word.contains(&file)));
            assert_eq!(shell.extension(), "sh");
        });
}

#[test]
fn only_powershell_scripts_are_wrapped_to_stop_on_errors_and_exit_codes() {
    check!().with_type::<String>().for_each(|script| {
        for known in &KNOWN {
            let Ok(shell) = known.name.parse::<Shell>();
            let wrapped = shell.wrap(script);
            if known.extension != "ps1" {
                assert_eq!(&wrapped, script);
                continue;
            }
            let suffix = concat!(
                "\nif ((Test-Path -LiteralPath variable:\\LASTEXITCODE)) ",
                "{ exit $LASTEXITCODE }"
            );
            let body = wrapped
                .strip_prefix("$ErrorActionPreference = 'stop'\n")
                .and_then(|rest| rest.strip_suffix(suffix));
            assert_eq!(body, Some(script.as_str()));
        }
    });
}
