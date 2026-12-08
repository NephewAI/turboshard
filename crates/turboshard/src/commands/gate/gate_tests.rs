//! Properties of the gate command over generated inputs and job results.

pub mod support;

use bolero::check;

use self::support::{GateCase, decide_with_no_newer_run};
use super::verdict::VerdictOutcome;
use crate::commands::commands_tests::support::CaseError;
use crate::commands::commands_tests::support::mock::run_case_on_runtime;
use crate::environment::ProcessEnvironment;
use crate::lib_tests::support::hosted_step_variables;

#[test]
fn running_the_gate_fails_by_its_verdict_and_a_cancellation_needs_github() {
    check!().with_type::<GateCase>().for_each(|case| {
        let inputs = case.gate_inputs();
        let environment =
            ProcessEnvironment::from_pairs(hosted_step_variables(Vec::new()))?;
        let passes = VerdictOutcome::from(&decide_with_no_newer_run(&inputs)?)
            == VerdictOutcome::Pass;
        let ran = run_case_on_runtime(inputs.judge_run(&environment))?;
        assert_eq!(ran.is_ok(), passes);
        Ok::<(), CaseError>(())
    });
}
