//! The shells a `run` step can name, wrapped as the runner wraps them.

use std::convert::Infallible;
use std::path::Path;
use std::str::FromStr;

/// What the runner puts before a PowerShell script.
const POWERSHELL_PREFIX: &str = "$ErrorActionPreference = 'stop'\n";

/// What the runner puts after it, so the last native exit code fails the step.
const POWERSHELL_SUFFIX: &str = concat!(
    "\nif ((Test-Path -LiteralPath variable:\\LASTEXITCODE)) ",
    "{ exit $LASTEXITCODE }"
);

/// A step's `shell`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Shell {
    /// No `shell:`: `bash -e {0}`.
    Default,
    /// `bash --noprofile --norc -eo pipefail {0}`.
    Bash,
    /// `sh -e {0}`.
    Sh,
    /// `pwsh -command ". '{0}'"`.
    Pwsh,
    /// `powershell -command ". '{0}'"`.
    Powershell,
    /// `python {0}`.
    Python,
    /// `cmd /D /E:ON /V:OFF /S /C "CALL "{0}""`.
    Cmd,
    /// A command with `{0}` for the script's path.
    Custom(String),
}

impl FromStr for Shell {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(match text.trim() {
            "" => Self::Default,
            "bash" => Self::Bash,
            "sh" => Self::Sh,
            "pwsh" => Self::Pwsh,
            "powershell" => Self::Powershell,
            "python" => Self::Python,
            "cmd" => Self::Cmd,
            custom => Self::Custom(custom.to_owned()),
        })
    }
}

impl Shell {
    /// The script file's extension.
    pub(crate) fn extension(&self) -> &'static str {
        match self {
            Self::Default | Self::Bash | Self::Sh | Self::Custom(_) => "sh",
            Self::Pwsh | Self::Powershell => "ps1",
            Self::Python => "py",
            Self::Cmd => "cmd",
        }
    }

    /// The command template, with `{0}` for the script, for word-taking shells.
    fn template(&self) -> Option<&str> {
        match self {
            Self::Default => Some("bash -e {0}"),
            Self::Bash => Some("bash --noprofile --norc -eo pipefail {0}"),
            Self::Sh => Some("sh -e {0}"),
            Self::Python => Some("python {0}"),
            Self::Custom(template) => Some(template),
            Self::Pwsh | Self::Powershell | Self::Cmd => None,
        }
    }

    /// The script as the runner writes it for this shell.
    pub(crate) fn wrap(&self, script: &str) -> String {
        match self {
            Self::Pwsh | Self::Powershell => {
                format!("{POWERSHELL_PREFIX}{script}{POWERSHELL_SUFFIX}")
            }
            _ => script.to_owned(),
        }
    }

    /// The program and its arguments that run the script at `script`.
    pub(crate) fn argv(&self, script: &Path) -> Vec<String> {
        let file = script.display().to_string();
        if let Some(template) = self.template() {
            let mut argv: Vec<String> = template
                .split_whitespace()
                .map(|word| word.replace("{0}", &file))
                .collect();
            if !template.contains("{0}") {
                argv.push(file);
            }
            return argv;
        }
        let powershell = |program: &str| {
            vec![
                program.to_owned(),
                "-command".to_owned(),
                format!(". '{file}'"),
            ]
        };
        match self {
            Self::Pwsh => powershell("pwsh"),
            Self::Powershell => powershell("powershell"),
            _ => ["cmd", "/D", "/E:ON", "/V:OFF", "/S", "/C"]
                .into_iter()
                .map(str::to_owned)
                .chain([format!("CALL \"{file}\"")])
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests;
