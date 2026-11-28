//! Properties of the jobs' results.

use bolero::check;

use super::{JobCount, JobResult, JobResults};
use crate::commands::gate::{
    Cancelled, Decision, Failed, Outcome, Reason, Verdict,
};
use crate::exit::Exit;

/// The plan's result and three other jobs'.
type Jobs = (JobResult, JobResult, JobResult, JobResult);

#[test]
fn the_rules_pass_all_green_then_fail_on_a_failure_then_ask_about_a_cancel() {
    check!().with_type::<Jobs>().exhaustive().for_each(
        |&(plan, first, second, third)| {
            let all = [first, second, third, plan];
            let count = |kind| {
                JobCount(all.iter().filter(|each| **each == kind).count())
            };
            let (failed, cancelled) =
                (count(JobResult::Failure), count(JobResult::Cancelled));
            let green = all.iter().all(|each| {
                matches!(each, JobResult::Success | JobResult::Skipped)
            });
            let wanted = if plan == JobResult::Success && green {
                Decision::Settled(Verdict::new(
                    Outcome::Pass,
                    Reason::AllSucceeded,
                ))
            } else if failed.0 > 0 {
                Decision::Failure(Failed(failed))
            } else if cancelled.0 > 0 {
                Decision::Cancelled(Cancelled(cancelled))
            } else {
                let reason = Reason::PlanDidNotRun { result: plan };
                Decision::Settled(Verdict::new(Outcome::Fail, reason))
            };
            assert_eq!(JobResults(all.to_vec()).judge(plan), wanted);
        },
    );
}

#[test]
fn a_count_says_one_job_or_n_jobs() {
    check!()
        .with_generator(0..4_usize)
        .exhaustive()
        .for_each(|count| {
            let wanted = match count {
                1 => "1 job".to_owned(),
                _ => format!("{count} jobs"),
            };
            assert_eq!(JobCount(*count).to_string(), wanted);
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
