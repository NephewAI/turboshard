//! Properties of running the gate.

pub mod support;

use bolero::check;

use self::support::{GateCase, decide_with_no_newer_run};
use super::{GateCommand, VerdictOutcome};
use crate::commands::tests::support::CaseError;
use crate::commands::tests::support::mock::RuntimeBlock;
use crate::environment::ProcessEnvironment;
use crate::tests::support::hosted_step_variables;

#[test]
fn running_the_gate_fails_by_its_verdict_and_a_cancellation_needs_github() {
    check!().with_type::<GateCase>().for_each(|case| {
        let inputs = case.gate_inputs();
        let environment =
            ProcessEnvironment::from_pairs(hosted_step_variables(Vec::new()))?;
        let passes = decide_with_no_newer_run(&inputs)?.to_outcome()
            == VerdictOutcome::Pass;
        let ran = RuntimeBlock::run_case(GateCommand::run_gate(
            &inputs,
            &environment,
        ))?;
        assert_eq!(ran.is_ok(), passes);
        Ok::<(), CaseError>(())
    });
}
