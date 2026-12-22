//! The declaration of the action's inputs and outputs, from which ghactions
//! reads inputs and writes `action.yml`.

use super::ActionInputs;
use super::captured::CapturedVars;

action_struct! {
    /// # Declared Action
    ///
    /// Every input and output of the action, shared by the plan, run, gate and
    /// install commands. The `command` input selects which command runs.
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
    command = "" : "plan, run, checkout-set, gate or install",
    config = ".github/turboshard.yml"
        : "Path of the YAML config file; the Pkl package renders one",
    github_token as "github-token" = "${{ github.token }}"
        : "Token for the runner and workflow-run APIs",
    profile = "default"
        : "Key of `profiles` naming the pools this run may use",
    runner_groups as "runner-groups" = ""
        : "Runner groups this run may use, each as name or name@time-factor, \
            space-separated; empty allows every group",
    max = ""
        : "Replace the config's max for this run, 1-256; empty keeps it",
    miss_limit as "miss-limit" = ""
        : "Replace the config's miss-limit for this run: the most missed tasks \
            to plan, or off; empty keeps it",
    scope = "" : "Which tasks run: all, or affected; empty keeps the \
        config's select.run",
    shards = "auto"
        : "Runners per job group: auto, a count from 1 to 256, or per-task",
    vars = "" : "Template variables, one key=value per line",
    force = "false" : "Plan and run every task, past the remote cache",
    defer_to as "defer-to" = "" : "Run id of an in-flight run whose \
        identical tasks this run leaves out",
    explain = ""
        : "Task ids whose placement to explain in the log, space-separated",
    shard = "" : "run, checkout-set: the shard's entry, as toJSON(matrix)",
    needs_context as "needs-context" = ""
        : "plan, run: the needs context for hooks and setups, as toJSON(needs)",
    vars_context as "vars-context" = ""
        : "plan, run: the vars context for hooks and setups, as toJSON(vars)",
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
    left : "plan: with defer-to, the matrices to run if the other run fails; \
            each shard runs every task it holds, dependencies included",
    skipped : "plan: with a plan hook's skip, why the plan holds nothing",
    deferred : "plan: with a plan hook's defer, why the run is deferred",
    failed : "run: ids of the tasks that failed, space-separated",
    bin : "install: path of the turboshard binary",
    sparse : "checkout-set: the shard's sparse-checkout patterns, one per \
        line; empty means a full checkout",
}

impl std::fmt::Debug for DeclaredAction {
    /// Prints no field, because `github_token` is a plain string that must not
    /// leak.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").finish_non_exhaustive()
    }
}

impl DeclaredAction {
    /// Lists the input names with hyphens, derived from the struct's field
    /// names.
    fn input_names() -> impl Iterator<Item = String> {
        Self::INPUT_FIELDS
            .iter()
            .map(|field| field.replace('_', "-"))
    }

    /// Lists the `INPUT_*` variable name for every input, as the runner names
    /// them.
    pub(super) fn variable_names() -> impl Iterator<Item = String> {
        Self::input_names()
            .map(|input| format!("INPUT_{}", input.to_uppercase()))
    }

    /// Collects every input whose `INPUT_*` variable is set, which is every
    /// input when the runner starts the step.
    pub(super) fn read_from_vars(vars: &CapturedVars) -> ActionInputs {
        let named = Self::input_names().zip(Self::variable_names());
        let read = |(input, variable): (String, String)| {
            Some((input, vars.get_value(variable)?.clone()))
        };
        named.filter_map(read).collect()
    }
}

#[cfg(test)]
mod action_tests;
