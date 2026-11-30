//! Shared test code for the inputs' properties.

use crate::commands::{FlagInput, PlanInputs};

impl FlagInput {
    /// The flag as the runner writes it.
    fn as_runner_text(self) -> &'static str {
        match self {
            Self::Off => "false",
            Self::On => "true",
        }
    }
}

impl PlanInputs {
    /// The variables the runner sets for these inputs.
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
        let scope = self.scope.map(|scope| scope.to_string());
        let defer = self.defer_to.map(|run| run.0.to_string());
        [
            ("INPUT_CONFIG", self.config.clone()),
            ("INPUT_PROFILE", self.profile.to_string()),
            ("INPUT_MAX", max.unwrap_or_default()),
            ("INPUT_SCOPE", scope.unwrap_or_default()),
            ("INPUT_SHARDS", self.shards.to_string()),
            ("INPUT_VARS", vars.join("\n")),
            ("INPUT_FORCE", self.force.as_runner_text().to_owned()),
            ("INPUT_SAMPLE", self.sample.0.to_string()),
            ("INPUT_DEFER-TO", defer.unwrap_or_default()),
            ("INPUT_VERIFY", self.verify.as_runner_text().to_owned()),
            ("INPUT_EXPLAIN", explain.join(" ")),
        ]
        .into_iter()
        .map(|(name, value)| (String::from(name), value))
        .collect()
    }
}

/// What can go wrong in a property, besides its assertions.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// An input that doesn't parse.
    #[error(transparent)]
    Input(#[from] crate::environment::InputError),
    /// JSON that doesn't write.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
