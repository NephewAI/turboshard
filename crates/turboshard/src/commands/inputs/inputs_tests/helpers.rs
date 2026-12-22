//! The helpers that the tests of this module share.

use turboshard_plan::{CacheForce, MissCap, SelectRun};

use crate::commands::PlanInputs;

/// Writes the flag as the runner sets it, as a string.
const fn to_flag_text(force: CacheForce) -> &'static str {
    match force {
        CacheForce::Off => "false",
        CacheForce::On => "true",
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

/// Writes the miss limit as the runner sets it, as a string.
fn to_miss_text(limit: MissCap) -> String {
    match limit {
        MissCap::Off => String::from("off"),
        MissCap::Most(most) => most.to_string(),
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
        let misses = self.miss_limit.map(to_miss_text);
        let scope = self.scope.map(to_scope_text);
        let defer = self.defer_to.map(|run| run.0.to_string());
        [
            ("INPUT_CONFIG", self.config.clone()),
            ("INPUT_PROFILE", self.profile.to_string()),
            ("INPUT_MAX", max.unwrap_or_default()),
            ("INPUT_MISS-LIMIT", misses.unwrap_or_default()),
            ("INPUT_SCOPE", scope.unwrap_or_default().to_owned()),
            ("INPUT_SHARDS", self.shards.to_string()),
            ("INPUT_VARS", vars.join("\n")),
            ("INPUT_FORCE", to_flag_text(self.force).to_owned()),
            ("INPUT_DEFER-TO", defer.unwrap_or_default()),
            ("INPUT_EXPLAIN", explain.join(" ")),
            ("INPUT_NEEDS-CONTEXT", String::new()),
            ("INPUT_VARS-CONTEXT", String::new()),
        ]
        .into_iter()
        .map(|(name, value)| (String::from(name), value))
        .collect()
    }
}
