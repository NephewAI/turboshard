//! Properties of how the gate inputs decide a verdict.

use bolero::check;

use super::*;
use crate::commands::commands_tests::command_cases::CaseError;
use crate::commands::commands_tests::command_cases::mock::run_case_on_runtime;
use crate::commands::gate::gate_tests::gate_verdict_cases::{
    GateCase, decide_with_no_newer_run,
};

#[test]
fn fail_wins_over_everything_and_pass_over_the_jobs() {
    check!().with_type::<GateCase>().for_each(|case| {
        let mut case = case.clone();
        case.fail = Some(String::from("held"));
        let held =
            GateVerdict::Requested(VerdictOutcome::Fail, String::from("held"));
        assert_eq!(decide_with_no_newer_run(&case.gate_inputs())?, held);
        case.fail = None;
        case.pass = Some(String::from("covered"));
        let covered = GateVerdict::Requested(
            VerdictOutcome::Pass,
            String::from("covered"),
        );
        assert_eq!(decide_with_no_newer_run(&case.gate_inputs())?, covered);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn results_without_a_plan_result_and_no_results_at_all_are_input_errors() {
    check!().with_type::<GateCase>().for_each(|case| {
        let mut inputs = case.judge_case().gate_inputs();
        inputs.plan_result = None;
        let is_refused = |inputs: &GateInputs| {
            let decided = inputs.decide_verdict(async || Ok(NewerRun::Absent));
            run_case_on_runtime(decided).is_ok_and(|decided| decided.is_err())
        };
        assert!(matches!(
            inputs.choose_ruling().err(),
            Some(GateError::NoPlanResult)
        ));
        assert!(is_refused(&inputs));
        inputs.results = None;
        assert!(matches!(
            inputs.choose_ruling().err(),
            Some(GateError::NothingToJudge)
        ));
        assert!(is_refused(&inputs));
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
