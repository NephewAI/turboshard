//! Properties of the gate's rules.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::commands::tests::support::CaseError;
use crate::environment::{InputName, InputValue, Inputs};
use crate::exit::Exit;

/// A gate's inputs, before they are built.
#[derive(Debug, Clone, TypeGenerator)]
struct Case {
    /// The `fail` input.
    fail: Option<Message>,
    /// The `pass` input.
    pass: Option<Message>,
    /// How each non-plan job ended.
    others: Vec<JobResult>,
    /// How the plan job ended.
    plan: JobResult,
}

impl Case {
    /// Every job's result, plan included.
    fn all(&self) -> JobResults {
        JobResults(self.others.iter().copied().chain([self.plan]).collect())
    }

    /// The inputs these cases make.
    fn inputs(&self) -> GateInputs {
        GateInputs {
            results: Some(JsonInput(self.all())),
            plan_result: Some(self.plan),
            pass: self.pass.clone(),
            fail: self.fail.clone(),
        }
    }

    /// The inputs as the runner sets them, every one a string.
    fn variables(&self) -> Result<Inputs, serde_json::Error> {
        let set = |name: &str, value: Option<&Message>| {
            let text = value.map(ToString::to_string).unwrap_or_default();
            (InputName::from(name), InputValue::from(text))
        };
        let results = Message::from(serde_json::to_string(&self.all())?);
        let plan = Message::from(self.plan.to_string());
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
    fn judged(&self) -> Self {
        Self {
            fail: None,
            pass: None,
            ..self.clone()
        }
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
        let mut case = case.judged();
        case.plan = JobResult::Success;
        let green = case.all().0.iter().all(|result| result.keeps_green());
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
fn a_failed_job_fails_the_gate_counting_exactly_the_failed_jobs() {
    check!().with_type::<Case>().for_each(|case| {
        let case = case.judged();
        let failed = case
            .all()
            .0
            .iter()
            .filter(|result| **result == JobResult::Failure)
            .count();
        let decision = case.inputs().decide()?;
        if failed == 0 {
            assert!(!matches!(decision, Decision::Failure(_)));
        } else {
            let failed = Failed(JobCount(failed));
            assert_eq!(decision, Decision::Failure(failed));
            assert_eq!(failed.verdict().outcome, Outcome::Fail);
        }
        Ok::<(), GateError>(())
    });
}

#[test]
fn github_is_asked_about_newer_runs_only_when_that_can_change_the_answer() {
    check!().with_type::<Case>().for_each(|case| {
        let results = case.all().0;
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
        .with_type::<(JobCount, NewerRun)>()
        .for_each(|(jobs, newer)| {
            let verdict = Cancelled(*jobs).judge(*newer);
            let expected = match newer {
                NewerRun::Exists => (Outcome::Pass, Reason::Replaced(*jobs)),
                NewerRun::Absent => {
                    (Outcome::Fail, Reason::CancelledWithNoNewerRun(*jobs))
                }
            };
            assert_eq!((verdict.outcome, verdict.reason), expected);
        });
}

#[test]
fn nothing_failed_or_cancelled_yet_no_successful_plan_fails_naming_it() {
    check!().with_type::<Case>().for_each(|case| {
        let mut case = case.judged();
        case.plan = JobResult::Skipped;
        case.others.retain(|result| result.keeps_green());
        let reason = Reason::PlanDidNotRun {
            result: JobResult::Skipped,
        };
        let verdict = Verdict::new(Outcome::Fail, reason);
        assert_eq!(case.inputs().decide()?, Decision::Settled(verdict));
        Ok::<(), GateError>(())
    });
}

#[test]
fn results_without_a_plan_result_and_no_results_at_all_are_input_errors() {
    check!().with_type::<Case>().for_each(|case| {
        let mut inputs = case.judged().inputs();
        inputs.plan_result = None;
        assert!(matches!(inputs.decide(), Err(GateError::NoPlanResult)));
        inputs.results = None;
        assert!(matches!(inputs.decide(), Err(GateError::NothingToJudge)));
    });
}

#[test]
fn the_gate_reads_its_inputs_from_the_runners_variables_and_decides_the_same() {
    check!().with_type::<Case>().for_each(|case| {
        let parsed: GateInputs = case.variables()?.parse()?;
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
            (Err(failure), None) => assert_eq!(failure.exit(), Exit::Other),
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
            Reason::PlanDidNotRun { result } => {
                assert!(text.contains(&result.to_string()));
            }
        }
    });
}
