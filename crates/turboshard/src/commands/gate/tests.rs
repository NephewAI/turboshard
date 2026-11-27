//! Properties of the gate's rules.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::commands::tests::support::CaseError;
use crate::environment::{InputName, InputValue, Inputs};
use crate::exit::Exit;

/// A gate's inputs, before they are built: the jobs are `job0`, `job1` and the plan job.
#[derive(Debug, Clone, TypeGenerator)]
struct Case {
    /// The `fail` input.
    fail: Option<Message>,
    /// The `pass` input.
    pass: Option<Message>,
    /// How each non-plan job ended.
    results: Vec<JobResult>,
    /// How the plan job ended.
    plan: JobResult,
}

impl Case {
    /// The needs these results make.
    fn needs(&self) -> Needs {
        let job = |result| Job {
            result,
            outputs: BTreeMap::new(),
        };
        let others = self
            .results
            .iter()
            .enumerate()
            .map(|(n, r)| (JobId::from(format!("job{n}")), job(*r)));
        Needs(others.chain([(JobId::plan(), job(self.plan))]).collect())
    }

    /// The inputs these cases make.
    fn inputs(&self) -> GateInputs {
        GateInputs {
            needs: Some(JsonInput(self.needs())),
            pass: self.pass.clone(),
            fail: self.fail.clone(),
            plan_job: JobId::plan(),
        }
    }

    /// Every job's result, plan included.
    fn all(&self) -> Vec<JobResult> {
        self.results.iter().copied().chain([self.plan]).collect()
    }
}

#[test]
fn fail_wins_over_everything() {
    check!().with_type::<Case>().for_each(|case| {
        let mut case = case.clone();
        case.fail = Some(Message::from("held"));
        let verdict = Verdict::new(
            Outcome::Fail,
            Reason::Requested(Message::from("held")),
        );
        assert_eq!(case.inputs().decide()?, Decision::Settled(verdict));
        Ok::<(), GateError>(())
    });
}

#[test]
fn pass_wins_over_the_jobs_when_fail_is_unset() {
    check!().with_type::<Case>().for_each(|case| {
        let mut case = case.clone();
        case.fail = None;
        case.pass = Some(Message::from("covered"));
        let verdict = Verdict::new(
            Outcome::Pass,
            Reason::Requested(Message::from("covered")),
        );
        assert_eq!(case.inputs().decide()?, Decision::Settled(verdict));
        Ok::<(), GateError>(())
    });
}

#[test]
fn a_successful_plan_and_jobs_that_succeeded_or_were_skipped_pass() {
    check!().with_type::<Case>().for_each(|case| {
        let mut case = case.clone();
        (case.fail, case.pass, case.plan) = (None, None, JobResult::Success);
        let green = case.all().iter().all(|result| {
            matches!(result, JobResult::Success | JobResult::Skipped)
        });
        let decision = case.inputs().decide()?;
        let passed = decision
            == Decision::Settled(Verdict::new(
                Outcome::Pass,
                Reason::AllSucceeded,
            ));
        assert_eq!(passed, green);
        Ok::<(), GateError>(())
    });
}

#[test]
fn a_failed_job_fails_the_gate_naming_exactly_the_failed_jobs() {
    check!().with_type::<Case>().for_each(|case| {
        let mut case = case.clone();
        (case.fail, case.pass) = (None, None);
        let failed: Vec<JobId> = case
            .needs()
            .0
            .into_iter()
            .filter(|(_, job)| job.result == JobResult::Failure)
            .map(|(id, _)| id)
            .collect();
        let decision = case.inputs().decide()?;
        if failed.is_empty() {
            assert!(!matches!(decision, Decision::Failure(_)));
        } else {
            let verdict = Failed(JobIds(failed.clone())).verdict();
            assert_eq!(decision, Decision::Failure(Failed(JobIds(failed))));
            assert_eq!(verdict.outcome, Outcome::Fail);
        }
        Ok::<(), GateError>(())
    });
}

#[test]
fn github_is_asked_about_newer_runs_only_when_that_can_change_the_answer() {
    check!().with_type::<Case>().for_each(|case| {
        let results = case.all();
        let asks = matches!(case.inputs().decide()?, Decision::Cancelled(_));
        let cancelled = results.contains(&JobResult::Cancelled);
        let failed = results.contains(&JobResult::Failure);
        assert_eq!(
            asks,
            case.fail.is_none() && case.pass.is_none() && !failed && cancelled
        );
        Ok::<(), GateError>(())
    });
}

#[test]
fn a_cancelled_run_passes_exactly_when_a_newer_run_replaced_it() {
    check!()
        .with_type::<(JobIds, NewerRun)>()
        .for_each(|(jobs, newer)| {
            let verdict = Cancelled(jobs.clone()).judge(*newer);
            let expected = match newer {
                NewerRun::Exists => {
                    (Outcome::Pass, Reason::Replaced(jobs.clone()))
                }
                NewerRun::Absent => (
                    Outcome::Fail,
                    Reason::CancelledWithNoNewerRun(jobs.clone()),
                ),
            };
            assert_eq!((verdict.outcome, verdict.reason), expected);
        });
}

#[test]
fn nothing_failed_or_cancelled_yet_no_successful_plan_fails_naming_it() {
    check!().with_type::<Case>().for_each(|case| {
        let mut case = case.clone();
        (case.fail, case.pass, case.plan) = (None, None, JobResult::Skipped);
        case.results.retain(|result| {
            matches!(result, JobResult::Success | JobResult::Skipped)
        });
        let reason = Reason::PlanDidNotRun {
            job: JobId::plan(),
            result: JobResult::Skipped,
        };
        let verdict = Verdict::new(Outcome::Fail, reason);
        assert_eq!(case.inputs().decide()?, Decision::Settled(verdict));
        Ok::<(), GateError>(())
    });
}

#[test]
fn a_plan_job_outside_the_needs_and_missing_needs_are_input_errors() {
    check!()
        .with_type::<(Case, JobId)>()
        .for_each(|(case, other)| {
            let mut case = case.clone();
            (case.fail, case.pass) = (None, None);
            let mut inputs = case.inputs();
            inputs.plan_job = other.clone();
            let known = case.needs().0.contains_key(other);
            match inputs.decide() {
                Err(GateError::UnknownPlanJob { plan_job, jobs }) => {
                    assert!(!known && plan_job == *other);
                    assert_eq!(jobs.0.len(), case.needs().0.len());
                }
                decided => assert!(known && decided.is_ok()),
            }
            inputs.needs = None;
            assert!(matches!(inputs.decide(), Err(GateError::NothingToJudge)));
        });
}

#[test]
fn the_gate_reads_its_inputs_from_the_runners_variables_and_decides_the_same() {
    check!().with_type::<Case>().for_each(|case| {
        let needs = serde_json::to_string(&case.needs())?;
        let set = |name: &str, value: Option<&Message>| {
            (
                InputName::from(name),
                InputValue::from(
                    value.map(ToString::to_string).unwrap_or_default(),
                ),
            )
        };
        let inputs: Inputs = [
            (InputName::from("needs"), InputValue::from(needs)),
            set("pass", case.pass.as_ref()),
            set("fail", case.fail.as_ref()),
            set("plan-job", Some(&Message::from("plan"))),
        ]
        .into_iter()
        .collect();
        let parsed: GateInputs = inputs.parse()?;
        let blank = |message: &Option<Message>| {
            message.clone().filter(|m| !m.as_ref().trim().is_empty())
        };
        let direct = GateInputs {
            pass: blank(&case.pass),
            fail: blank(&case.fail),
            ..case.inputs()
        };
        assert_eq!(parsed.decide()?, direct.decide()?);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn running_the_gate_exits_by_its_verdict_and_stops_at_what_is_not_built() {
    check!().with_type::<Case>().for_each(|case| {
        let inputs = case.inputs();
        let outcome = match inputs.decide()? {
            Decision::Settled(verdict) => Some(verdict.outcome.exit()),
            Decision::Failure(_) => Some(Exit::TaskFailed),
            Decision::Cancelled(_) => None,
        };
        match (Gate::run(&inputs), outcome) {
            (Ok(code), Some(exit)) => {
                assert_eq!(format!("{code:?}"), format!("{:?}", exit.code()));
            }
            (Err(report), None) => assert_eq!(Exit::of(&report), Exit::Other),
            _ => return Err(CaseError::Unexpected),
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn every_outcome_and_job_result_reads_and_exits_as_documented() {
    check!().with_type::<(Outcome, JobResult)>().for_each(
        |(outcome, result)| {
            let code = match outcome {
                Outcome::Pass => Exit::Success,
                Outcome::Fail => Exit::TaskFailed,
            };
            assert_eq!(outcome.exit(), code);
            let json = serde_json::to_string(result);
            assert_eq!(
                json.map(|text| text.trim_matches('"').to_owned()).ok(),
                Some(result.to_string())
            );
        },
    );
}

#[test]
fn a_reason_reads_as_a_sentence_naming_its_jobs() {
    check!().with_type::<Reason>().for_each(|reason| {
        let text = reason.to_string();
        match reason {
            Reason::Requested(message) => assert_eq!(text, message.to_string()),
            Reason::AllSucceeded => assert!(text.contains("succeeded")),
            Reason::JobsFailed(jobs)
            | Reason::Replaced(jobs)
            | Reason::CancelledWithNoNewerRun(jobs) => {
                assert!(text.contains(&jobs.to_string()));
            }
            Reason::PlanDidNotRun { job, result } => assert!(
                text.contains(&job.to_string())
                    && text.contains(&result.to_string())
            ),
        }
    });
}
