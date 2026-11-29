//! The shells a `run` step can name.

use std::convert::Infallible;
use std::path::Path;
use std::str::FromStr;

/// A step's `shell`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ScriptShell {
    /// No `shell:`: `bash -e {0}`.
    Default,
    /// `bash --noprofile --norc -eo pipefail {0}`.
    Bash,
    /// `sh -e {0}`.
    Sh,
    /// `python {0}`.
    Python,
    /// A command with `{0}` for the script's path.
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
    /// The script file's extension.
    pub(crate) const fn script_extension(&self) -> &'static str {
        match self {
            Self::Python => "py",
            _ => "sh",
        }
    }

    /// The command template, with `{0}` for the script.
    fn script_template(&self) -> &str {
        match self {
            Self::Default => "bash -e {0}",
            Self::Bash => "bash --noprofile --norc -eo pipefail {0}",
            Self::Sh => "sh -e {0}",
            Self::Python => "python {0}",
            Self::Custom(template) => template,
        }
    }

    /// The program and its arguments that run the script at `script`.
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
mod tests;
