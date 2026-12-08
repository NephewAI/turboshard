//! The input structs of the `plan` and `run` commands, read from the runner's
//! `INPUT_*` variables.

mod var_lines;
mod verify_walks;

use bolero_generator::TypeGenerator;
use serde::Deserialize;
use turboshard_plan::{
    CacheForce, MatrixEntry, MaxRunners, ProfileName, RunId, SelectRun,
    ShardCount,
};

pub use self::var_lines::{TaskIds, VarLines};
pub use self::verify_walks::VerifyWalks;
use crate::environment::JsonInput;

/// # Plan Command Inputs
///
/// The inputs of `command: plan`, one field per action input with its default.
///
/// # Examples
///
/// ```
/// use turboshard::PlanInputs;
/// use turboshard::ActionInputs;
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
    /// Path of the YAML config file, relative to the checkout; the Pkl package
    /// can render one.
    #[serde(default = "PlanInputs::default_config")]
    #[generator(
        <String as ::bolero_generator::TypeGeneratorWithParams>::gen_with()
            .chars('a'..='c')
            .len(1usize..=3)
    )]
    pub config: String,
    /// Key of the config's `profiles` that names the runner pools this run may
    /// use.
    #[serde(default = "PlanInputs::default_profile")]
    pub profile: ProfileName,
    /// Replaces the config's `max` runner count for this run, from 1 to 256;
    /// `None` keeps the config value.
    #[serde(default)]
    pub max: Option<MaxRunners>,
    /// Selects which tasks run, `all` or `affected`; `None` keeps the config's
    /// `select.run`.
    #[serde(default)]
    pub scope: Option<SelectRun>,
    /// Runners per job group: `auto`, a count from 1 to 256, or `per-task`.
    #[serde(default)]
    pub shards: ShardCount,
    /// Template variables for the config, one `key=value` pair per line.
    #[serde(default)]
    pub vars: VarLines,
    /// Plans and runs every task, bypassing the remote cache.
    #[serde(default)]
    pub force: CacheForce,
    /// Run id of an in-flight run; tasks with identical hashes in that run are
    /// left out of this plan.
    #[serde(default)]
    pub defer_to: Option<RunId>,
    /// Also hashes with the stock turbo walk and fails on any difference from
    /// the planner hashes.
    #[serde(default)]
    pub verify: VerifyWalks,
    /// Space-separated task ids whose placement the log explains.
    #[serde(default)]
    pub explain: TaskIds,
}

/// # Run Command Inputs
///
/// The inputs of `command: run`, which runs the tasks of one shard.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RunInputs {
    /// Path of the YAML config file, read for its setups; `None` uses the
    /// default path.
    #[serde(default)]
    pub config: Option<String>,
    /// Whether to bypass the remote cache as the plan did; `None` means false.
    #[serde(default)]
    pub force: Option<CacheForce>,
    /// The shard's matrix entry, passed as `toJSON(matrix)`.
    pub shard: JsonInput<MatrixEntry>,
}

impl PlanInputs {
    /// # Default Config Path
    ///
    /// Gives the config path used when the `config` input is unset,
    /// `.github/turboshard.yml`.
    #[must_use]
    pub fn default_config() -> String {
        String::from(".github/turboshard.yml")
    }

    /// # Default Profile Name
    ///
    /// Gives the profile used when the `profile` input is unset, `default`.
    #[must_use]
    pub fn default_profile() -> ProfileName {
        ProfileName::from("default")
    }
}

#[cfg(test)]
mod inputs_tests;
