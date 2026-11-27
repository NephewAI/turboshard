//! The action's inputs and outputs: ghactions reads them and writes action.yml.

/// The listed action: every command's inputs, and the outputs of all of them.
#[derive(ghactions::Actions, Clone, bolero_generator::TypeGenerator)]
#[action(
    name = "turboshard",
    description = "Shard Turborepo tasks across GitHub Actions runners by \
        cache misses, task tags and live runner capacity.",
    author = "NephewAI",
    icon = "layers",
    color = "blue",
    path = "./action/action.yml",
    installer = "./action/install.sh"
)]
pub struct Action {
    /// plan, run, gate or install
    #[input(description = "plan, run, gate or install", default = "")]
    pub(super) command: String,
    /// Path of the YAML config file
    #[input(
        description = "Path of the YAML config file; the Pkl package \
        renders one",
        default = ".github/turboshard.yml"
    )]
    pub(super) config: String,
    /// Token for the runner and workflow-run APIs
    #[input(name = "github-token", default = "${{ github.token }}")]
    #[input(description = "Token for the runner and workflow-run APIs")]
    pub(super) github_token: String,
    /// Key of `profiles` naming the pools this run may use
    #[input(
        description = "Key of `profiles` naming the pools this run may use",
        default = "default"
    )]
    pub(super) profile: String,
    /// Replace the config's max for this run
    #[input(
        description = "Replace the config's max for this run, 1-256; empty \
        keeps it",
        default = ""
    )]
    pub(super) max: String,
    /// Template variables, one key=value per line
    #[input(
        description = "Template variables, one key=value per line",
        default = ""
    )]
    pub(super) vars: String,
    /// Plan and run every task, past the remote cache
    #[input(
        description = "Plan and run every task, past the remote cache",
        default = "false"
    )]
    pub(super) force: String,
    /// Keep every nth planned task, for measurements
    #[input(
        description = "Keep every nth planned task, for measurements. 0 \
        keeps all",
        default = "0"
    )]
    pub(super) sample: String,
    /// Run id of an in-flight run whose identical tasks this run leaves out
    #[input(
        name = "defer-to",
        description = "Run id of an in-flight run \
        whose identical tasks this run leaves out",
        default = ""
    )]
    pub(super) defer_to: String,
    /// Also hash with turbo's stock walk, and fail on any difference
    #[input(
        description = "Also hash with turbo's stock walk, and fail on any \
        difference",
        default = "false"
    )]
    pub(super) verify: String,
    /// Task ids whose placement to explain in the log
    #[input(
        description = "Task ids whose placement to explain in the log, \
        space-separated",
        default = ""
    )]
    pub(super) explain: String,
    /// The shard's matrix entry
    #[input(
        description = "The shard's matrix entry, as toJSON(matrix)",
        default = ""
    )]
    pub(super) shard: String,
    /// Every needed job's result
    #[input(
        description = "gate: every needed job's result, as \
        toJSON(needs.*.result)",
        default = ""
    )]
    pub(super) results: String,
    /// The plan job's result
    #[input(
        name = "plan-result",
        description = "gate: the plan job's result, as needs.<plan job>.result",
        default = ""
    )]
    pub(super) plan_result: String,
    /// Pass with this message, without judging the jobs
    #[input(
        description = "Pass with this message, without judging the jobs",
        default = ""
    )]
    pub(super) pass: String,
    /// Fail with this message; wins over pass
    #[input(
        description = "Fail with this message; wins over pass",
        default = ""
    )]
    pub(super) fail: String,

    /// plan: one matrix per job group, as a JSON object
    #[output(description = "plan: one matrix per job group, as a JSON object")]
    pub(super) matrices: String,
    /// plan: shards per job group, as a JSON object
    #[output(description = "plan: shards per job group, as a JSON object")]
    pub(super) counts: String,
    /// plan: true when nothing needs to run
    #[output(description = "plan: true when nothing needs to run")]
    pub(super) empty: String,
    /// plan: planned task count
    #[output(description = "plan: planned task count")]
    pub(super) tasks: String,
    /// plan: planned seconds
    #[output(description = "plan: planned seconds")]
    pub(super) seconds: String,
    /// plan: with defer-to, the matrices to run if the other run fails
    #[output(description = "plan: with defer-to, the matrices to run if \
        the other run fails")]
    pub(super) left: String,
    /// run and gate: ids of the tasks that failed, space-separated
    #[output(description = "run and gate: ids of the tasks that failed, \
        space-separated")]
    pub(super) failed: String,
    /// install: path of the turboshard binary
    #[output(description = "install: path of the turboshard binary")]
    pub(super) bin: String,
}

#[cfg(test)]
mod tests;
