//! Properties of running the gate.

pub mod support;

use bolero::check;

use self::support::Case;
use super::{Decision, Gate, Outcome};
use crate::commands::tests::support::CaseError;
use crate::environment::Environment;

#[test]
fn running_the_gate_fails_by_its_verdict_and_a_cancellation_needs_a_token() {
    check!().with_type::<Case>().for_each(|case| {
        let inputs = case.inputs();
        let environment = Environment::from_pairs([])?;
        let passes = match inputs.decide()? {
            Decision::Settled(verdict) => {
                Some(verdict.outcome == Outcome::Pass)
            }
            Decision::Failure(_) => Some(false),
            Decision::Cancelled(_) => None,
        };
        match (Gate::run(&inputs, &environment), passes) {
            (Ok(()), Some(true)) | (Err(_), Some(false) | None) => {}
            _ => return Err(CaseError::Unexpected),
        }
        Ok::<(), CaseError>(())
    });
}
