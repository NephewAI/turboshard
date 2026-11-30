//! The `runner` context.

use super::SetupContexts;
use serde_json::{Value, json};

impl SetupContexts {
    /// The `runner` context.
    pub(in super::super) fn runner_value(&self) -> Value {
        let runner = &self.runner;
        let shown = |path: &Option<std::path::PathBuf>| {
            path.as_ref().map(|p| p.display().to_string())
        };
        json!({
            "os": runner.os.map(|os| os.to_string()),
            "arch": runner.arch.map(|arch| arch.to_string()),
            "name": runner.name,
            "temp": shown(&runner.temp),
            "tool_cache": shown(&runner.tool_cache),
        })
    }
}
