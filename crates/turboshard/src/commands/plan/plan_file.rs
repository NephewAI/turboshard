//! plan.json: the planner's plan under the record of the run that made it.

use serde::Serialize;
use turboshard_plan::{
    CacheForce, Event, MaxRunners, ProfileName, RunAttempt, RunId, Sha,
    ShardPlan, TemplateVars,
};

use crate::commands::PlanInputs;
use crate::logging::ProgramVersions;
use turboshard_setups::RunContext as Workflow;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::cache::RunKey;
use turboshard_turbo::version::TurboVersion;

/// The turbo this build links, and how it hashed.
#[derive(Debug, Serialize)]
struct HashingTurbo {
    /// The version.
    version: TurboVersion,
    /// Whether it is the repository's own turbo, as the version guard ensures.
    linked: bool,
    /// Which walk hashed.
    hasher: String,
}

/// The run the plan is for.
#[derive(Debug, Serialize)]
struct PlannedRun {
    /// The run.
    id: RunId,
    /// The attempt.
    attempt: RunAttempt,
    /// The commit.
    sha: Sha,
    /// The event.
    event: Event,
}

/// The inputs that shaped the plan.
#[derive(Debug, Serialize)]
struct ShapingInputs<'a> {
    /// The profile.
    profile: &'a ProfileName,
    /// The cap given as an input.
    max: Option<MaxRunners>,
    /// Whether the run was forced.
    force: bool,
    /// The template variables.
    vars: &'a TemplateVars,
}

/// The plan as stored: the run that made it, and the planner's plan.
#[derive(Debug, Serialize)]
pub(super) struct PlanFile<'a> {
    /// turboshard's version.
    turboshard: String,
    /// The turbo that hashed.
    turbo: HashingTurbo,
    /// The run.
    run: PlannedRun,
    /// The inputs.
    inputs: ShapingInputs<'a>,
    /// The planner's plan.
    #[serde(flatten)]
    plan: &'a ShardPlan,
}

impl<'a> PlanFile<'a> {
    /// The plan made for `inputs` in the `workflow` run, under the run's record.
    pub(super) fn new(
        inputs: &'a PlanInputs,
        workflow: &Workflow,
        plan: &'a ShardPlan,
    ) -> Self {
        let run = turboshard_plan::RunContext::from(workflow);
        let versions = ProgramVersions::from_binary();
        Self {
            turboshard: versions.turboshard,
            turbo: HashingTurbo {
                version: versions.turbo,
                linked: true,
                hasher: "shared-walk".to_owned(),
            },
            run: PlannedRun {
                id: run.run_id,
                attempt: run.run_attempt,
                sha: run.sha,
                event: run.event,
            },
            inputs: ShapingInputs {
                profile: &inputs.profile,
                max: inputs.max,
                force: CacheForce::from(inputs.force) == CacheForce::On,
                vars: &inputs.vars.0,
            },
            plan,
        }
    }
}

/// Stores `plan` under `key` and waits for the uploads; a failure warns.
pub(super) async fn store_plan_in_cache<Plan: Serialize + Sync>(
    cache: &RemoteCache,
    key: &RunKey,
    plan: &Plan,
) {
    let stored = cache.put_plan(key, plan).await;
    stored
        .inspect_err(|error| tracing::warn!(%error, "couldn't store plan.json"))
        .ok();
    let finished = cache.finish_uploads().await;
    finished
        .inspect_err(|error| {
            tracing::warn!(%error, "couldn't finish the remote cache uploads");
        })
        .ok();
}
