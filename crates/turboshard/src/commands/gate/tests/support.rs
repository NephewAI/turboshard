//! Shared by the gate's properties.

use bolero_generator::TypeGenerator;

use crate::commands::gate::GateInputs;
use crate::commands::gate::job_results::{JobCount, JobResult, JobResults};
use crate::commands::gate::verdict::{GateVerdict, NewerRun};
use crate::commands::tests::support::CaseError;
use crate::commands::tests::support::mock::run_case_on_runtime;
use crate::environment::{ActionInputs, JsonInput};

/// A gate's inputs, before they are built.
#[derive(Debug, Clone, TypeGenerator)]
pub struct GateCase {
    /// The `fail` input.
    pub fail: Option<String>,
    /// The `pass` input.
    pub pass: Option<String>,
    /// How each non-plan job ended.
    pub others: Vec<JobResult>,
    /// How the plan job ended.
    pub plan: JobResult,
}

impl GateCase {
    /// Every job's result, plan included.
    pub fn all_results(&self) -> JobResults {
        JobResults(self.others.iter().copied().chain([self.plan]).collect())
    }

    /// The inputs these cases make.
    pub fn gate_inputs(&self) -> GateInputs {
        GateInputs {
            results: Some(JsonInput(self.all_results())),
            plan_result: Some(self.plan),
            pass: self.pass.clone(),
            fail: self.fail.clone(),
        }
    }

    /// The inputs as the runner sets them, every one a string.
    pub fn input_variables(&self) -> Result<ActionInputs, serde_json::Error> {
        let set = |name: &str, value: Option<&String>| {
            let text = value.map(ToString::to_string).unwrap_or_default();
            (String::from(name), text)
        };
        let results = serde_json::to_string(&self.all_results())?;
        let plan = self.plan.to_string();
        Ok([
            set("results", Some(&results)),
            set("plan-result", Some(&plan)),
            set("pass", self.pass.as_ref()),
            set("fail", self.fail.as_ref()),
        ]
        .into_iter()
        .collect())
    }

    /// The same case with `fail` and `pass` unset, so the jobs decide.
    pub fn judge_case(&self) -> Self {
        Self {
            fail: None,
            pass: None,
            ..self.clone()
        }
    }
}

/// The plan's result and three other jobs'.
pub(crate) type FourJobResults = (JobResult, JobResult, JobResult, JobResult);

/// The verdict the rules give, and whether it asks about a newer run.
pub(crate) fn apply_verdict_rules(
    jobs: FourJobResults,
    newer: NewerRun,
) -> (GateVerdict, bool) {
    let (plan, first, second, third) = jobs;
    let all = [first, second, third, plan];
    let count =
        |kind| JobCount(all.iter().filter(|each| **each == kind).count());
    let (failed, cancelled) =
        (count(JobResult::Failure), count(JobResult::Cancelled));
    let green = all
        .iter()
        .all(|each| matches!(each, JobResult::Success | JobResult::Skipped));
    if plan == JobResult::Success && green {
        (GateVerdict::AllSucceeded, false)
    } else if failed.0 > 0 {
        (GateVerdict::JobsFailed(failed), false)
    } else if cancelled.0 > 0 && newer == NewerRun::Exists {
        (GateVerdict::Replaced(cancelled), true)
    } else if cancelled.0 > 0 {
        (GateVerdict::CancelledWithNoNewerRun(cancelled), true)
    } else {
        (GateVerdict::PlanDidNotRun(plan), false)
    }
}

/// What the inputs decide, with no newer run to find.
pub(crate) fn decide_with_no_newer_run(
    inputs: &GateInputs,
) -> Result<GateVerdict, CaseError> {
    let decided = inputs.decide_verdict(async || Ok(NewerRun::Absent));
    run_case_on_runtime(decided)?
        .map_err(|error| CaseError::msg(format!("{error:?}")))
}
