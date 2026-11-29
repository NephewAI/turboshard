//! The `runner` context.

use super::SetupContexts;
use crate::expr::{build_object, show_text};
use serde_json::Value;

impl SetupContexts {
    /// The `runner` context.
    pub(in super::super) fn runner_value(&self) -> Value {
        let runner = &self.runner;
        let text = |value: Option<&str>| value.map_or(Value::Null, show_text);
        let shown = |path: &Option<std::path::PathBuf>| {
            path.as_ref().map(|p| p.display().to_string())
        };
        let temp = shown(&runner.temp);
        let tool_cache = shown(&runner.tool_cache);
        let os = runner.os.map(|os| os.to_string());
        let arch = runner.arch.map(|arch| arch.to_string());
        build_object([
            ("os", text(os.as_deref())),
            ("arch", text(arch.as_deref())),
            ("name", text(runner.name.as_ref().map(AsRef::as_ref))),
            ("temp", text(temp.as_deref())),
            ("tool_cache", text(tool_cache.as_deref())),
        ])
    }
}
