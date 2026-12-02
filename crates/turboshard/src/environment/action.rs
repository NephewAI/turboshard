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
        entrypoint = "./action/index.ts"
    )]
    ;
    command = "" : "plan, run, gate or install",
    config = ".github/turboshard.yml"
        : "Path of the YAML config file; the Pkl package renders one",
    github_token as "github-token" = "${{ github.token }}"
        : "Token for the runner and workflow-run APIs",
    profile = "default"
        : "Key of `profiles` naming the pools this run may use",
    max = ""
        : "Replace the config's max for this run, 1-256; empty keeps it",
    scope = "" : "Which tasks run: all, or affected; empty keeps the \
        config's select.run",
    shards = "auto"
        : "Runners per job group: auto, a count from 1 to 256, or per-task",
    vars = "" : "Template variables, one key=value per line",
    force = "false" : "Plan and run every task, past the remote cache",
    sample = "0"
        : "Keep every nth planned task, for measurements. 0 keeps all",
    defer_to as "defer-to" = "" : "Run id of an in-flight run whose \
        identical tasks this run leaves out",
    verify = "false"
        : "Also hash with turbo's stock walk, and fail on any difference",
    explain = ""
        : "Task ids whose placement to explain in the log, space-separated",
    shard = "" : "The shard's matrix entry, as toJSON(matrix)",
    results = ""
        : "gate: every needed job's result, as toJSON(needs.*.result)",
    plan_result as "plan-result" = ""
        : "gate: the plan job's result, as needs.<plan job>.result",
    pass = "" : "Pass with this message, without judging the jobs",
    fail = "" : "Fail with this message; wins over pass",
    ;
    matrices : "plan: one matrix per job group, as a JSON object",
    counts : "plan: shards per job group, as a JSON object",
    empty : "plan: true when nothing needs to run",
    tasks : "plan: planned task count",
    seconds : "plan: planned seconds",
    left : "plan: with defer-to, the matrices to run if the other run fails",
    failed : "run and gate: ids of the tasks that failed, space-separated",
    bin : "install: path of the turboshard binary",
}

#[cfg(test)]
mod tests;
