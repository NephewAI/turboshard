//! The action's inputs and outputs: ghactions reads them and writes action.yml.

use super::ActionInputs;
use super::captured::CapturedVars;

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

impl std::fmt::Debug for DeclaredAction {
    /// Prints no field, since `github_token` is a plain string.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").finish_non_exhaustive()
    }
}

impl DeclaredAction {
    /// The inputs' names, hyphens kept, from the struct's fields.
    fn input_names() -> impl Iterator<Item = String> {
        Self::INPUT_FIELDS
            .iter()
            .map(|field| field.replace('_', "-"))
    }

    /// Every variable that carries an input, as the runner names it.
    pub(super) fn variable_names() -> impl Iterator<Item = String> {
        Self::input_names()
            .map(|input| format!("INPUT_{}", input.to_uppercase()))
    }

    /// Every input set in its variable; the runner sets them all.
    pub(super) fn read_from_vars(vars: &CapturedVars) -> ActionInputs {
        let named = Self::input_names().zip(Self::variable_names());
        let read = |(input, variable): (String, String)| {
            Some((input, vars.get_value(variable)?.clone()))
        };
        named.filter_map(read).collect()
    }
}

#[cfg(test)]
mod tests;
