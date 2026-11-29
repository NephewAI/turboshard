//! plan.json: the planner's plan under the header of the run that made it.

use serde::Serialize;
use turboshard_plan::{
    CacheForce, Event, MaxRunners, PlanRequest, ProfileName, RunAttempt,
    RunContext, RunId, Sha, ShardPlan, TemplateVars,
};

use super::timing::PlanTimings;
use crate::commands::PlanInputs;
use crate::logging::ProgramVersions;
use turboshard_turbo::version::TurboVersion;

/// The turbo this build links, and how it hashed.
#[derive(Debug, Serialize)]
struct TurboHeader<'a> {
    /// The version.
    version: &'a TurboVersion,
    /// Whether it is the repository's own turbo, as the version guard ensures.
    linked: bool,
    /// Which walk hashed.
    hasher: String,
}

/// The run the plan is for.
#[derive(Debug, Serialize)]
struct RunHeader<'a> {
    /// The run.
    id: RunId,
    /// The attempt.
    attempt: RunAttempt,
    /// The commit.
    sha: &'a Sha,
    /// The event.
    event: &'a Event,
}

/// The inputs that shaped the plan.
#[derive(Debug, Serialize)]
struct InputsHeader<'a> {
    /// The profile.
    profile: &'a ProfileName,
    /// The cap given as an input.
    max: Option<MaxRunners>,
    /// Whether the run was forced.
    force: bool,
    /// The template variables.
    vars: &'a TemplateVars,
}

/// The plan as stored: a header, the timings and the planner's plan.
#[derive(Debug, Serialize)]
pub(super) struct PlanFile<'a> {
    /// turboshard's version.
    turboshard: &'a String,
    /// The turbo that hashed.
    turbo: TurboHeader<'a>,
    /// The run.
    run: RunHeader<'a>,
    /// The inputs.
    inputs: InputsHeader<'a>,
    /// How long each step took.
    timings_ms: PlanTimings,
    /// The planner's plan.
    #[serde(flatten)]
    plan: &'a ShardPlan,
}

/// What the header records besides the plan.
#[derive(Debug, Clone, Copy)]
pub(super) struct PlanHeader<'a> {
    /// The build's versions.
    pub(super) versions: &'a ProgramVersions,
    /// The run.
    pub(super) run: &'a RunContext,
    /// The profile.
    pub(super) profile: &'a ProfileName,
    /// The `max` input.
    pub(super) max: Option<MaxRunners>,
    /// The `force` input.
    pub(super) force: CacheForce,
    /// The `vars` input.
    pub(super) vars: &'a TemplateVars,
    /// The timings so far.
    pub(super) timings: PlanTimings,
}

impl<'a> PlanHeader<'a> {
    /// The header of the plan `request` made for `inputs`.
    pub(super) fn new(
        versions: &'a ProgramVersions,
        inputs: &'a PlanInputs,
        request: &'a PlanRequest,
        timings: PlanTimings,
    ) -> Self {
        Self {
            versions,
            run: &request.run,
            profile: &inputs.profile,
            max: inputs.max,
            force: request.force,
            vars: &request.vars,
            timings,
        }
    }
}

impl<'a> PlanFile<'a> {
    /// The plan under its header.
    pub(super) fn new(header: PlanHeader<'a>, plan: &'a ShardPlan) -> Self {
        Self {
            turboshard: &header.versions.turboshard,
            turbo: TurboHeader {
                version: &header.versions.turbo,
                linked: true,
                hasher: "shared-walk".to_owned(),
            },
            run: RunHeader {
                id: header.run.run_id,
                attempt: header.run.run_attempt,
                sha: &header.run.sha,
                event: &header.run.event,
            },
            inputs: InputsHeader {
                profile: header.profile,
                max: header.max,
                force: header.force == CacheForce::On,
                vars: header.vars,
            },
            timings_ms: header.timings,
            plan,
        }
    }
}
