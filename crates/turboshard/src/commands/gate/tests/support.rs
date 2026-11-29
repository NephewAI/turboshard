//! Shared by the gate's properties.

use bolero_generator::TypeGenerator;

use crate::commands::gate::{
    GateInputs, JobCount, JobResult, JobResults, NewerRun, Verdict,
};
use crate::commands::tests::support::CaseError;
use crate::commands::tests::support::mock::RuntimeBlock;
use crate::environment::{ActionInputs, JsonInput};

/// A gate's inputs, before they are built.
#[derive(Debug, Clone, TypeGenerator)]
pub struct Case {
    /// The `fail` input.
    pub fail: Option<String>,
    /// The `pass` input.
    pub pass: Option<String>,
    /// How each non-plan job ended.
    pub others: Vec<JobResult>,
    /// How the plan job ended.
    pub plan: JobResult,
}

impl Case {
    /// Every job's result, plan included.
    pub fn all(&self) -> JobResults {
        JobResults(self.others.iter().copied().chain([self.plan]).collect())
    }

    /// The inputs these cases make.
    pub fn inputs(&self) -> GateInputs {
        GateInputs {
            results: Some(JsonInput(self.all())),
            plan_result: Some(self.plan),
            pass: self.pass.clone(),
            fail: self.fail.clone(),
        }
    }

    /// The inputs as the runner sets them, every one a string.
    pub fn variables(&self) -> Result<ActionInputs, serde_json::Error> {
        let set = |name: &str, value: Option<&String>| {
            let text = value.map(ToString::to_string).unwrap_or_default();
            (String::from(name), text)
        };
        let results = serde_json::to_string(&self.all())?;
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
    pub fn judged(&self) -> Self {
        Self {
            fail: None,
            pass: None,
            ..self.clone()
        }
    }
}

/// The plan's result and three other jobs'.
pub(crate) type Jobs = (JobResult, JobResult, JobResult, JobResult);

/// The verdict the rules give, and whether it asks about a newer run.
pub(crate) fn expected_verdict(jobs: Jobs, newer: NewerRun) -> (Verdict, bool) {
    let (plan, first, second, third) = jobs;
    let all = [first, second, third, plan];
    let count =
        |kind| JobCount(all.iter().filter(|each| **each == kind).count());
    let (failed, cancelled) =
        (count(JobResult::Failure), count(JobResult::Cancelled));
    let green = all.iter().all(|each| each.keeps_green());
    if plan == JobResult::Success && green {
        (Verdict::AllSucceeded, false)
    } else if failed.0 > 0 {
        (Verdict::JobsFailed(failed), false)
    } else if cancelled.0 > 0 && newer == NewerRun::Exists {
        (Verdict::Replaced(cancelled), true)
    } else if cancelled.0 > 0 {
        (Verdict::CancelledWithNoNewerRun(cancelled), true)
    } else {
        (Verdict::PlanDidNotRun(plan), false)
    }
}

/// What the inputs decide, with no newer run to find.
pub(crate) fn decided_verdict(
    inputs: &GateInputs,
) -> Result<Verdict, CaseError> {
    let decided = inputs.decide(async || Ok(NewerRun::Absent));
    Ok(RuntimeBlock::run_case(decided)??)
}
