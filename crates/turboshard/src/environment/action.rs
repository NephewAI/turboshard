//! The action's inputs and outputs: ghactions reads them and writes action.yml.

action_struct! {
    /// Every command's inputs, and the outputs of all of them.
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
    ;
    /// plan, run, gate or install
    #[input(description = "plan, run, gate or install", default = "")]
    command,
    /// Path of the YAML config file
    #[input(
        description = "Path of the YAML config file; the Pkl package \
        renders one",
        default = ".github/turboshard.yml"
    )]
    config,
    /// Token for the runner and workflow-run APIs
    #[input(name = "github-token", default = "${{ github.token }}")]
    #[input(description = "Token for the runner and workflow-run APIs")]
    github_token,
    /// Key of `profiles` naming the pools this run may use
    #[input(
        description = "Key of `profiles` naming the pools this run may use",
        default = "default"
    )]
    profile,
    /// Replace the config's max for this run
    #[input(
        description = "Replace the config's max for this run, 1-256; empty \
        keeps it",
        default = ""
    )]
    max,
    /// Template variables, one key=value per line
    #[input(
        description = "Template variables, one key=value per line",
        default = ""
    )]
    vars,
    /// Plan and run every task, past the remote cache
    #[input(
        description = "Plan and run every task, past the remote cache",
        default = "false"
    )]
    force,
    /// Keep every nth planned task, for measurements
    #[input(
        description = "Keep every nth planned task, for measurements. 0 \
        keeps all",
        default = "0"
    )]
    sample,
    /// Run id of an in-flight run whose identical tasks this run leaves out
    #[input(
        name = "defer-to",
        description = "Run id of an in-flight run \
        whose identical tasks this run leaves out",
        default = ""
    )]
    defer_to,
    /// Also hash with turbo's stock walk, and fail on any difference
    #[input(
        description = "Also hash with turbo's stock walk, and fail on any \
        difference",
        default = "false"
    )]
    verify,
    /// Task ids whose placement to explain in the log
    #[input(
        description = "Task ids whose placement to explain in the log, \
        space-separated",
        default = ""
    )]
    explain,
    /// The shard's matrix entry
    #[input(
        description = "The shard's matrix entry, as toJSON(matrix)",
        default = ""
    )]
    shard,
    /// Every needed job's result
    #[input(
        description = "gate: every needed job's result, as \
        toJSON(needs.*.result)",
        default = ""
    )]
    results,
    /// The plan job's result
    #[input(
        name = "plan-result",
        description = "gate: the plan job's result, as needs.<plan job>.result",
        default = ""
    )]
    plan_result,
    /// Pass with this message, without judging the jobs
    #[input(
        description = "Pass with this message, without judging the jobs",
        default = ""
    )]
    pass,
    /// Fail with this message; wins over pass
    #[input(
        description = "Fail with this message; wins over pass",
        default = ""
    )]
    fail,
    ;
    /// plan: one matrix per job group, as a JSON object
    #[output(description = "plan: one matrix per job group, as a JSON object")]
    matrices,
    /// plan: shards per job group, as a JSON object
    #[output(description = "plan: shards per job group, as a JSON object")]
    counts,
    /// plan: true when nothing needs to run
    #[output(description = "plan: true when nothing needs to run")]
    empty,
    /// plan: planned task count
    #[output(description = "plan: planned task count")]
    tasks,
    /// plan: planned seconds
    #[output(description = "plan: planned seconds")]
    seconds,
    /// plan: with defer-to, the matrices to run if the other run fails
    #[output(description = "plan: with defer-to, the matrices to run if \
        the other run fails")]
    left,
    /// run and gate: ids of the tasks that failed, space-separated
    #[output(description = "run and gate: ids of the tasks that failed, \
        space-separated")]
    failed,
    /// install: path of the turboshard binary
    #[output(description = "install: path of the turboshard binary")]
    bin,
}

#[cfg(test)]
mod tests;
