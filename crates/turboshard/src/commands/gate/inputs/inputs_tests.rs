//! How the gate inputs decide a verdict.

use rstest::rstest;

use super::*;
use crate::commands::commands_tests::helpers::run_case_on_runtime;
use crate::commands::gate::job_results::JobCount;
use crate::environment::ActionInputs;
use JobResult::{Failure, Success};

/// What the inputs decide, with no newer run to find.
fn decide_with_no_newer_run(inputs: &GateInputs) -> eyre::Result<GateVerdict> {
    let decided = inputs.decide_verdict(async || Ok(NewerRun::Absent));
    run_case_on_runtime(decided).unwrap()
}

/// Builds inputs that judge `results`, the plan job being the last of them.
fn judge_inputs(results: &[JobResult]) -> GateInputs {
    GateInputs {
        results: Some(JsonInput(JobResults(results.to_vec()))),
        plan_result: results.last().copied(),
        pass: None,
        fail: None,
    }
}

#[rstest]
#[case::fail_beats_pass(
    Some("held"), Some("covered"), &[Success], "held", VerdictOutcome::Fail
)]
#[case::fail_beats_the_jobs(
    Some("held"), None, &[Success], "held", VerdictOutcome::Fail
)]
#[case::pass_beats_the_jobs(
    None, Some("covered"), &[Failure], "covered", VerdictOutcome::Pass
)]
fn fail_wins_over_everything_and_pass_over_the_jobs(
    #[case] fail: Option<&str>,
    #[case] pass: Option<&str>,
    #[case] results: &[JobResult],
    #[case] message: &str,
    #[case] outcome: VerdictOutcome,
) {
    let inputs = GateInputs {
        fail: fail.map(str::to_owned),
        pass: pass.map(str::to_owned),
        ..judge_inputs(results)
    };
    let wanted = GateVerdict::Requested(outcome, message.to_owned());
    assert_eq!(decide_with_no_newer_run(&inputs).unwrap(), wanted);
}

#[rstest]
#[case::results_without_a_plan_result(
    GateInputs { plan_result: None, ..judge_inputs(&[Success]) },
    "`results` needs"
)]
#[case::no_results_at_all(
    GateInputs { results: None, ..judge_inputs(&[Success]) },
    "the gate has nothing to judge"
)]
fn inputs_that_cannot_be_judged_are_input_errors(
    #[case] inputs: GateInputs,
    #[case] message: &str,
) {
    let refused = inputs.choose_ruling().err().expect("a refusal");
    assert!(refused.to_string().starts_with(message), "{refused}");
    let decided = decide_with_no_newer_run(&inputs).unwrap_err();
    assert!(decided.to_string().starts_with(message), "{decided}");
}

#[rstest]
#[case::judged_by_the_jobs(
    r#"["success","failure"]"#,
    "failure",
    "",
    "",
    GateVerdict::JobsFailed(JobCount(1))
)]
#[case::blank_pass_is_unset(
    r#"["success"]"#,
    "success",
    " \n",
    "",
    GateVerdict::AllSucceeded
)]
#[case::blank_fail_is_unset(
    r#"["cancelled"]"#,
    "cancelled",
    "",
    "\t",
    GateVerdict::CancelledWithNoNewerRun(JobCount(1))
)]
#[case::pass_set(
    r#"["failure"]"#, "failure", "covered", "",
    GateVerdict::Requested(VerdictOutcome::Pass, "covered".into())
)]
#[case::fail_set(
    r#"["success"]"#, "success", "", "held",
    GateVerdict::Requested(VerdictOutcome::Fail, "held".into())
)]
fn the_gate_reads_its_inputs_from_the_runners_variables(
    #[case] results: &str,
    #[case] plan: &str,
    #[case] pass: &str,
    #[case] fail: &str,
    #[case] wanted: GateVerdict,
) {
    let set = |name: &str, value: &str| (name.to_owned(), value.to_owned());
    let variables: ActionInputs = [
        set("results", results),
        set("plan-result", plan),
        set("pass", pass),
        set("fail", fail),
    ]
    .into_iter()
    .collect();
    let parsed: GateInputs = variables.parse_into().unwrap();
    assert_eq!(decide_with_no_newer_run(&parsed).unwrap(), wanted);
}
