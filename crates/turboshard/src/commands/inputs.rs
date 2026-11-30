//! The inputs of `plan` and `run`, as the runner sets them.

mod flag;
mod lines;
mod scope;

use bolero_generator::TypeGenerator;
use serde::Deserialize;
use turboshard_plan::{
    MatrixEntry, MaxRunners, ProfileName, RunId, ShardCount,
};

pub use self::flag::{FlagInput, SampleEvery};
pub use self::lines::{TaskIds, VarLines, VarsError};
pub use self::scope::ScopeInput;
use crate::environment::JsonInput;

/// Inputs of `command: plan`; each doc comment is the input's description.
///
/// # Examples
///
/// ```
/// use turboshard::commands::PlanInputs;
/// use turboshard::environment::ActionInputs;
///
/// let inputs: ActionInputs = [("max", "48"), ("vars", "spot=on\nsha=abc")]
///     .into_iter()
///     .map(|(name, value)| (String::from(name), String::from(value)))
///     .collect();
/// let plan: PlanInputs = inputs.parse_into().unwrap();
/// assert_eq!(plan.max, "48".parse().ok());
/// assert_eq!(plan.vars.0.len(), 2);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
pub struct PlanInputs {
    /// Path of the YAML config file; the Pkl package renders one
    #[serde(default = "PlanInputs::default_config")]
    #[generator(
        <String as ::bolero_generator::TypeGeneratorWithParams>::gen_with()
            .chars('a'..='c')
            .len(1usize..=3)
    )]
    pub config: String,
    /// Key of `profiles` naming the pools this run may use
    #[serde(default = "PlanInputs::default_profile")]
    pub profile: ProfileName,
    /// Replace the config's max for this run, 1-256; empty keeps it
    #[serde(default)]
    pub max: Option<MaxRunners>,
    /// Which tasks run: all, or affected; empty keeps the config's select.run
    #[serde(default)]
    pub scope: Option<ScopeInput>,
    /// Runners per job group: auto, a count from 1 to 256, or per-task
    #[serde(default)]
    pub shards: ShardCount,
    /// Template variables, one key=value per line
    #[serde(default)]
    pub vars: VarLines,
    /// Plan and run every task, past the remote cache
    #[serde(default)]
    pub force: FlagInput,
    /// Keep every nth planned task, for measurements. 0 keeps all
    #[serde(default)]
    pub sample: SampleEvery,
    /// Run id of an in-flight run whose identical tasks this run leaves out
    #[serde(default)]
    pub defer_to: Option<RunId>,
    /// Also hash with turbo's stock walk, and fail on any difference
    #[serde(default)]
    pub verify: FlagInput,
    /// Task ids whose placement to explain in the log, space-separated
    #[serde(default)]
    pub explain: TaskIds,
}

/// Inputs of `command: run`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RunInputs {
    /// Path of the YAML config file, for its setups; empty keeps the default
    #[serde(default)]
    pub config: Option<String>,
    /// Run every task past the remote cache, as the plan did; empty is false
    #[serde(default)]
    pub force: Option<FlagInput>,
    /// The shard's matrix entry, as toJSON(matrix)
    pub shard: JsonInput<MatrixEntry>,
}

impl PlanInputs {
    /// Where the config is when the input says nothing.
    #[must_use]
    pub fn default_config() -> String {
        String::from(".github/turboshard.yml")
    }

    /// The profile when the input says nothing.
    #[must_use]
    pub fn default_profile() -> ProfileName {
        ProfileName::from("default")
    }
}

#[cfg(test)]
mod tests;
