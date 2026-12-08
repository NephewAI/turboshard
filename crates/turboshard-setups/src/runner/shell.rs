//! This module holds the shells that a `run` step can name.

use std::convert::Infallible;
use std::path::Path;
use std::str::FromStr;

/// The `shell` of a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ScriptShell {
    /// No `shell:` was given, so the script runs as `bash -e {0}`.
    Default,
    /// The `bash --noprofile --norc -eo pipefail {0}` command.
    Bash,
    /// The `sh -e {0}` command.
    Sh,
    /// The `python {0}` command.
    Python,
    /// A command that uses `{0}` for the path of the script.
    Custom(String),
}

impl FromStr for ScriptShell {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(match text.trim() {
            "" => Self::Default,
            "bash" => Self::Bash,
            "sh" => Self::Sh,
            "python" => Self::Python,
            custom => Self::Custom(custom.to_owned()),
        })
    }
}

impl ScriptShell {
    /// Returns the extension of the script file.
    pub(crate) const fn script_extension(&self) -> &'static str {
        match self {
            Self::Python => "py",
            _ => "sh",
        }
    }

    /// Returns the command template, with `{0}` standing for the script.
    fn script_template(&self) -> &str {
        match self {
            Self::Default => "bash -e {0}",
            Self::Bash => "bash --noprofile --norc -eo pipefail {0}",
            Self::Sh => "sh -e {0}",
            Self::Python => "python {0}",
            Self::Custom(template) => template,
        }
    }

    /// Builds the program and arguments that run the script at `script`.
    pub(crate) fn build_argv(&self, script: &Path) -> Vec<String> {
        let file = script.display().to_string();
        let template = self.script_template();
        let words = template
            .split_whitespace()
            .map(|word| word.replace("{0}", &file));
        words
            .chain((!template.contains("{0}")).then(|| file.clone()))
            .collect()
    }
}

#[cfg(test)]
mod shell_tests;
