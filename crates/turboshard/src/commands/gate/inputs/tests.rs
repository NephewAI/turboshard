//! Properties of the gate's inputs.

use bolero::check;

use super::*;
use crate::commands::gate::tests::support::{
    GateCase, decide_with_no_newer_run,
};
use crate::commands::tests::support::CaseError;

#[test]
fn fail_wins_over_everything() {
    check!().with_type::<GateCase>().for_each(|case| {
        let mut case = case.clone();
        case.fail = Some(String::from("held"));
        let verdict =
            GateVerdict::Requested(VerdictOutcome::Fail, String::from("held"));
        assert_eq!(decide_with_no_newer_run(&case.gate_inputs())?, verdict);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn pass_wins_over_the_jobs_when_fail_is_unset() {
    check!().with_type::<GateCase>().for_each(|case| {
        let mut case = case.clone();
        case.fail = None;
        case.pass = Some(String::from("covered"));
        let verdict = GateVerdict::Requested(
            VerdictOutcome::Pass,
            String::from("covered"),
        );
        assert_eq!(decide_with_no_newer_run(&case.gate_inputs())?, verdict);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn results_without_a_plan_result_and_no_results_at_all_are_input_errors() {
    check!().with_type::<GateCase>().for_each(|case| {
        let mut inputs = case.judge_case().gate_inputs();
        inputs.plan_result = None;
        assert!(matches!(
            decide_with_no_newer_run(&inputs),
            Err(CaseError::Gate(GateError::NoPlanResult))
        ));
        inputs.results = None;
        assert!(matches!(
            decide_with_no_newer_run(&inputs),
            Err(CaseError::Gate(GateError::NothingToJudge))
        ));
    });
}

#[test]
fn the_gate_reads_its_inputs_from_the_runners_variables_and_decides_the_same() {
    check!().with_type::<GateCase>().for_each(|case| {
        let parsed: GateInputs = case.input_variables()?.parse_into()?;
        let blank = |message: &Option<String>| {
            message.clone().filter(|m| !m.as_str().trim().is_empty())
        };
        let direct = GateInputs {
            pass: blank(&case.pass),
            fail: blank(&case.fail),
            ..case.gate_inputs()
        };
        assert_eq!(
            decide_with_no_newer_run(&parsed)?,
            decide_with_no_newer_run(&direct)?
        );
        Ok::<(), CaseError>(())
    });
}
