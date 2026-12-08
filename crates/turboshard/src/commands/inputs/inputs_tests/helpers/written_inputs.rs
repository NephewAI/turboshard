//! Shared test code that writes the inputs as the runner sets them.

use turboshard_plan::{CacheForce, SelectRun};

use crate::commands::PlanInputs;
use crate::commands::inputs::VerifyWalks;

/// Writes the flag as the runner sets it, as a string.
const fn to_flag_text(force: CacheForce) -> &'static str {
    match force {
        CacheForce::Off => "false",
        CacheForce::On => "true",
    }
}

/// Writes the verify flag as the runner sets it, as a string.
const fn to_verify_text(verify: VerifyWalks) -> &'static str {
    match verify {
        VerifyWalks::Skip => "false",
        VerifyWalks::Check => "true",
    }
}

/// Writes the scope as the runner sets it, as a string.
const fn to_scope_text(scope: SelectRun) -> &'static str {
    match scope {
        SelectRun::Misses => "misses",
        SelectRun::Affected => "affected",
        SelectRun::All => "all",
    }
}

impl PlanInputs {
    /// Builds the variables that the runner sets for these inputs.
    pub(crate) fn to_runner_variables(&self) -> Vec<(String, String)> {
        let vars: Vec<String> = self
            .vars
            .0
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect();
        let explain: Vec<String> =
            self.explain.0.iter().map(ToString::to_string).collect();
        let max = self.max.map(|max| max.to_string());
        let scope = self.scope.map(to_scope_text);
        let defer = self.defer_to.map(|run| run.0.to_string());
        [
            ("INPUT_CONFIG", self.config.clone()),
            ("INPUT_PROFILE", self.profile.to_string()),
            ("INPUT_MAX", max.unwrap_or_default()),
            ("INPUT_SCOPE", scope.unwrap_or_default().to_owned()),
            ("INPUT_SHARDS", self.shards.to_string()),
            ("INPUT_VARS", vars.join("\n")),
            ("INPUT_FORCE", to_flag_text(self.force).to_owned()),
            ("INPUT_DEFER-TO", defer.unwrap_or_default()),
            ("INPUT_VERIFY", to_verify_text(self.verify).to_owned()),
            ("INPUT_EXPLAIN", explain.join(" ")),
        ]
        .into_iter()
        .map(|(name, value)| (String::from(name), value))
        .collect()
    }
}
