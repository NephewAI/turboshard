//! The action's inputs and outputs: ghactions reads them and writes action.yml.

use ghactions::{ActionTrait, Actions, ActionsError};

use super::{InputName, InputValue, Inputs};

/// The listed action: every command's inputs, and the outputs of all of them.
#[derive(Actions, Clone, bolero_generator::TypeGenerator)]
#[action(
    name = "turboshard",
    description = "Shard Turborepo tasks across GitHub Actions runners by cache misses, task tags and live runner capacity.",
    author = "NephewAI",
    icon = "layers",
    color = "blue",
    path = "./action/action.yml",
    installer = "./action/install.sh"
)]
pub struct Action {
    /// plan, run, gate or install
    #[input(description = "plan, run, gate or install", default = "")]
    command: String,
    /// Path of the YAML config file
    #[input(
        description = "Path of the YAML config file; the Pkl package renders one",
        default = ".github/turboshard.yml"
    )]
    config: String,
    /// Token for the runner and workflow-run APIs
    #[input(
        name = "github-token",
        description = "Token for the runner and workflow-run APIs",
        default = "${{ github.token }}"
    )]
    github_token: String,
    /// Key of `profiles` naming the pools this run may use
    #[input(
        description = "Key of `profiles` naming the pools this run may use",
        default = "default"
    )]
    profile: String,
    /// Replace the config's max for this run
    #[input(
        description = "Replace the config's max for this run, 1-256; empty keeps it",
        default = ""
    )]
    max: String,
    /// Template variables, one key=value per line
    #[input(
        description = "Template variables, one key=value per line",
        default = ""
    )]
    vars: String,
    /// Plan and run every task, past the remote cache
    #[input(
        description = "Plan and run every task, past the remote cache",
        default = "false"
    )]
    force: String,
    /// Keep every nth planned task, for measurements
    #[input(
        description = "Keep every nth planned task, for measurements. 0 keeps all",
        default = "0"
    )]
    sample: String,
    /// Run id of an in-flight run whose identical tasks this run leaves out
    #[input(
        name = "defer-to",
        description = "Run id of an in-flight run whose identical tasks this run leaves out",
        default = ""
    )]
    defer_to: String,
    /// Also hash with turbo's stock walk, and fail on any difference
    #[input(
        description = "Also hash with turbo's stock walk, and fail on any difference",
        default = "false"
    )]
    verify: String,
    /// Task ids whose placement to explain in the log
    #[input(
        description = "Task ids whose placement to explain in the log, space-separated",
        default = ""
    )]
    explain: String,
    /// The shard's matrix entry
    #[input(
        description = "The shard's matrix entry, as toJSON(matrix)",
        default = ""
    )]
    shard: String,
    /// Every needed job's result
    #[input(
        description = "gate: every needed job's result, as toJSON(needs.*.result)",
        default = ""
    )]
    results: String,
    /// The plan job's result
    #[input(
        name = "plan-result",
        description = "gate: the plan job's result, as needs.<plan job>.result",
        default = ""
    )]
    plan_result: String,
    /// Pass with this message, without judging the jobs
    #[input(
        description = "Pass with this message, without judging the jobs",
        default = ""
    )]
    pass: String,
    /// Fail with this message; wins over pass
    #[input(
        description = "Fail with this message; wins over pass",
        default = ""
    )]
    fail: String,

    /// plan: one matrix per job group, as a JSON object
    #[output(description = "plan: one matrix per job group, as a JSON object")]
    matrices: String,
    /// plan: shards per job group, as a JSON object
    #[output(description = "plan: shards per job group, as a JSON object")]
    counts: String,
    /// plan: true when nothing needs to run
    #[output(description = "plan: true when nothing needs to run")]
    empty: String,
    /// plan: planned task count
    #[output(description = "plan: planned task count")]
    tasks: String,
    /// plan: planned seconds
    #[output(description = "plan: planned seconds")]
    seconds: String,
    /// plan: with defer-to, the matrices to run if the other run fails
    #[output(
        description = "plan: with defer-to, the matrices to run if the other run fails"
    )]
    left: String,
    /// run and gate: ids of the tasks that failed, space-separated
    #[output(
        description = "run and gate: ids of the tasks that failed, space-separated"
    )]
    failed: String,
    /// install: path of the turboshard binary
    #[output(description = "install: path of the turboshard binary")]
    bin: String,
}

impl std::fmt::Debug for Action {
    /// Prints no field, since `github_token` is a plain string.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").finish_non_exhaustive()
    }
}

impl Action {
    /// The inputs as ghactions read them from `INPUT_*`, by name.
    pub(super) fn read() -> Result<Inputs, ActionsError> {
        Ok(Self::init()?.into_inputs())
    }

    /// Every input as a name and value, hyphens kept.
    fn into_inputs(self) -> Inputs {
        let pairs = [
            ("command", self.command),
            ("config", self.config),
            ("github-token", self.github_token),
            ("profile", self.profile),
            ("max", self.max),
            ("vars", self.vars),
            ("force", self.force),
            ("sample", self.sample),
            ("defer-to", self.defer_to),
            ("verify", self.verify),
            ("explain", self.explain),
            ("shard", self.shard),
            ("results", self.results),
            ("plan-result", self.plan_result),
            ("pass", self.pass),
            ("fail", self.fail),
        ];
        let named = pairs.into_iter().map(|(name, value)| {
            (InputName::from(name), InputValue::from(value))
        });
        named.collect()
    }
}

#[cfg(test)]
mod tests;
