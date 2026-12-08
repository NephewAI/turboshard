//! This module holds the properties of the shells that a step names.

use std::path::PathBuf;

use bolero::check;

use super::ScriptShell;

/// A shell that the runner knows by name, with its program and script
/// extension.
struct KnownShell {
    /// What `shell:` says.
    name: &'static str,
    /// The program that runs the script.
    program: &'static str,
    /// The extension of the script file.
    extension: &'static str,
}

/// Each shell that the runner knows by name.
const KNOWN: [KnownShell; 4] = [
    KnownShell {
        name: "",
        program: "bash",
        extension: "sh",
    },
    KnownShell {
        name: "bash",
        program: "bash",
        extension: "sh",
    },
    KnownShell {
        name: "sh",
        program: "sh",
        extension: "sh",
    },
    KnownShell {
        name: "python",
        program: "python",
        extension: "py",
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
            let Ok(shell) = known.name.parse::<ScriptShell>();
            let argv = shell.build_argv(&PathBuf::from("/w/step.sh"));
            assert_eq!(argv.first().map(String::as_str), Some(known.program));
            assert!(argv.iter().any(|word| word.contains("/w/step.sh")));
            assert_eq!(shell.script_extension(), known.extension);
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
            let Ok(shell) = text.parse::<ScriptShell>();
            assert_eq!(shell, ScriptShell::Custom(trimmed.to_owned()));
            let file = format!("/w/step-{number}.sh");
            let argv = shell.build_argv(&PathBuf::from(&file));
            let words = trimmed.split_whitespace().count();
            let spliced = trimmed.contains("{0}");
            let expected = words.saturating_add(usize::from(!spliced));
            assert_eq!(argv.len(), expected);
            assert!(argv.iter().any(|word| word.contains(&file)));
            assert_eq!(shell.script_extension(), "sh");
        });
}
