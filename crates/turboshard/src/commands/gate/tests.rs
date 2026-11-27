//! Properties of running the gate.

pub mod support;

use bolero::check;

use self::support::Case;
use super::{Decision, Gate};
use crate::commands::tests::support::CaseError;
use crate::environment::Environment;
use crate::exit::Exit;

#[test]
fn running_the_gate_exits_by_its_verdict_and_a_cancellation_needs_a_token() {
    check!().with_type::<Case>().for_each(|case| {
        let inputs = case.inputs();
        let environment = Environment::from_pairs([])?;
        let outcome = match inputs.decide()? {
            Decision::Settled(verdict) => Some(verdict.outcome.exit()),
            Decision::Failure(_) => Some(Exit::TaskFailed),
            Decision::Cancelled(_) => None,
        };
        match (Gate::run(&inputs, &environment), outcome) {
            (Ok(code), Some(exit)) => {
                assert_eq!(format!("{code:?}"), format!("{:?}", exit.code()));
            }
            (Err(failure), None) => assert_eq!(failure.exit(), Exit::Config),
            _ => return Err(CaseError::Unexpected),
        }
        Ok::<(), CaseError>(())
    });
}
