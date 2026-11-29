//! Properties of the gate's inputs.

use bolero::check;

use crate::actions::protocol::Message;
use crate::commands::gate::tests::support::Case;
use crate::commands::gate::{
    Decision, GateError, GateInputs, Outcome, Reason, Verdict,
};
use crate::commands::tests::support::CaseError;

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
        let parsed: GateInputs = case.variables()?.parse_into()?;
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
