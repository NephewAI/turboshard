//! The `runner` context.

use super::Contexts;
use crate::actions::setups::expr::{build_object, show_text};
use crate::environment::{RunnerArch, RunnerOs};
use serde_json::Value;

/// How the runner's operating system and architecture are spelled.
struct Spelling;

impl Spelling {
    /// The operating system as GitHub spells it.
    fn os(os: RunnerOs) -> &'static str {
        match os {
            RunnerOs::Linux => "Linux",
            RunnerOs::Windows => "Windows",
            RunnerOs::MacOs => "macOS",
        }
    }

    /// The architecture as GitHub spells it.
    fn arch(arch: RunnerArch) -> &'static str {
        match arch {
            RunnerArch::X86 => "X86",
            RunnerArch::X64 => "X64",
            RunnerArch::Arm => "ARM",
            RunnerArch::Arm64 => "ARM64",
        }
    }
}

impl Contexts {
    /// The `runner` context.
    pub(in super::super) fn runner_value(&self) -> Value {
        let runner = &self.runner;
        let text = |value: Option<&str>| value.map_or(Value::Null, show_text);
        let shown = |path: &Option<std::path::PathBuf>| {
            path.as_ref().map(|p| p.display().to_string())
        };
        let temp = shown(&runner.temp);
        let tool_cache = shown(&runner.tool_cache);
        build_object([
            ("os", text(runner.os.map(Spelling::os))),
            ("arch", text(runner.arch.map(Spelling::arch))),
            ("name", text(runner.name.as_ref().map(AsRef::as_ref))),
            ("temp", text(temp.as_deref())),
            ("tool_cache", text(tool_cache.as_deref())),
        ])
    }
}
