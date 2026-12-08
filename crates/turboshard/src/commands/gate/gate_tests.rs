//! Running the gate command over job results.

use rstest::rstest;

use super::GateInputs;
use crate::commands::commands_tests::helpers::run_case_on_runtime;
use crate::commands::gate::job_results::{JobResult, JobResults};
use crate::environment::{JsonInput, ProcessEnvironment};
use crate::lib_tests::helpers::hosted_step_variables;
use JobResult::{Cancelled, Failure, Skipped, Success};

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
#[case::all_green(judge_inputs(&[Success, Skipped, Success]), true)]
#[case::a_failed_job(judge_inputs(&[Failure, Success]), false)]
#[case::the_plan_skipped(judge_inputs(&[Success, Skipped]), false)]
#[case::a_cancellation_asks_github(judge_inputs(&[Cancelled, Success]), false)]
#[case::pass_input(
    GateInputs { pass: Some("covered".into()), ..judge_inputs(&[Failure]) },
    true
)]
#[case::fail_input(
    GateInputs { fail: Some("held".into()), ..judge_inputs(&[Success]) },
    false
)]
fn running_the_gate_fails_by_its_verdict_and_a_cancellation_needs_github(
    #[case] inputs: GateInputs,
    #[case] passes: bool,
) {
    let variables = hosted_step_variables(Vec::new());
    let environment = ProcessEnvironment::from_pairs(variables).unwrap();
    let ran = run_case_on_runtime(inputs.judge_run(&environment)).unwrap();
    assert_eq!(ran.is_ok(), passes, "{ran:?}");
}
