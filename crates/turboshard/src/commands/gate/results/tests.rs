//! Properties of the jobs' results.

use bolero::check;

use super::{JobCount, JobResult};
use crate::commands::gate::tests::support::Case;
use crate::commands::gate::{
    Decision, Failed, GateError, Outcome, Reason, Verdict,
};
use crate::exit::Exit;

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
