//! The input structs of the `plan` and `run` commands, read from the runner's
//! `INPUT_*` variables.

mod var_lines;

use bolero_generator::{TypeGenerator, ValueGenerator as _};
use serde::Deserialize;
use serde_json::Value;
use turboshard_config::RunnerGroups;
use turboshard_plan::{
    CacheForce, MaxRunners, MissCap, ProfileName, RoutedShard, RunId,
    SelectRun, ShardCount,
};
use turboshard_setups::JobContexts;

pub use self::var_lines::{TaskIds, VarLines};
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
#[derive(Debug, Clone, PartialEq, Deserialize, TypeGenerator)]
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
    /// The runner groups this run may use, such as `epyc trx@2.2`; a pool
    /// whose group isn't listed takes no shards. `None` allows every group.
    #[serde(default)]
    pub runner_groups: Option<RunnerGroups>,
    /// Replaces the config's `max` runner count for this run, from 1 to 256;
    /// `None` keeps the config value.
    #[serde(default)]
    pub max: Option<MaxRunners>,
    /// Replaces the `most` of the config's `miss-limit` for this run, or lifts
    /// the limit with `off`; `None` keeps the config's limit.
    #[serde(default)]
    pub miss_limit: Option<MissCap>,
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
    /// Space-separated task ids whose placement the log explains.
    #[serde(default)]
    pub explain: TaskIds,
    /// The `needs` context that the plan hooks read, passed as
    /// `toJSON(needs)`; `None` gives them an empty one.
    #[serde(default)]
    #[generator(bolero_generator::produce::<()>().map_gen(|()| None))]
    pub needs_context: Option<JsonInput<Value>>,
    /// The `vars` context that the plan hooks read, passed as `toJSON(vars)`;
    /// `None` gives them an empty one.
    #[serde(default)]
    #[generator(bolero_generator::produce::<()>().map_gen(|()| None))]
    pub vars_context: Option<JsonInput<Value>>,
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
    /// The shard's routed entry, passed as `toJSON(matrix)`; `run` reads the
    /// full entry from the stored plan.
    pub shard: JsonInput<RoutedShard>,
    /// The `needs` context that the setups read, passed as `toJSON(needs)`;
    /// `None` gives them an empty one.
    #[serde(default)]
    pub needs_context: Option<JsonInput<Value>>,
    /// The `vars` context that the setups read, passed as `toJSON(vars)`;
    /// `None` gives them an empty one.
    #[serde(default)]
    pub vars_context: Option<JsonInput<Value>>,
}

/// # Checkout Set Command Inputs
///
/// The inputs of `command: checkout-set`, which a shard job runs before
/// `actions/checkout` to learn which files to check out.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct CheckoutSetInputs {
    /// The shard's routed entry, passed as `toJSON(matrix)`.
    pub shard: JsonInput<RoutedShard>,
}

impl RunInputs {
    /// # Job Contexts
    ///
    /// Reads the `needs` and `vars` inputs as the contexts that the setups
    /// read, with an empty object for each input that is unset.
    #[must_use]
    pub fn read_job_contexts(&self) -> JobContexts {
        read_job_inputs(self.needs_context.as_ref(), self.vars_context.as_ref())
    }
}

/// Reads the `needs` and `vars` inputs, an empty object for each unset one.
fn read_job_inputs(
    needs: Option<&JsonInput<Value>>,
    vars: Option<&JsonInput<Value>>,
) -> JobContexts {
    let defaults = JobContexts::default();
    let read = |given: Option<&JsonInput<Value>>, empty: Value| {
        given.map_or(empty, |json| json.0.clone())
    };
    JobContexts {
        needs: read(needs, defaults.needs),
        vars: read(vars, defaults.vars),
    }
}

impl PlanInputs {
    /// # Job Contexts
    ///
    /// Reads the `needs` and `vars` inputs as the contexts that the plan hooks
    /// read, with an empty object for each input that is unset.
    #[must_use]
    pub fn read_job_contexts(&self) -> JobContexts {
        read_job_inputs(self.needs_context.as_ref(), self.vars_context.as_ref())
    }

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
