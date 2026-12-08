//! Properties of the `plan` and `run` input structs when they are read from the
//! runner's variables.

pub(crate) mod helpers;

use bolero::check;
use turboshard_plan::PlanRequest;

use super::{PlanInputs, RunInputs};
use crate::environment::{ActionInputs, ProcessEnvironment};
use crate::lib_tests::helpers::shared_mocks::CaseError;
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;

#[test]
fn plan_inputs_parse_back_from_the_runners_variables() {
    check!().with_type::<PlanInputs>().for_each(|plan| {
        let parsed = ProcessEnvironment::from_pairs(hosted_step_variables(
            plan.to_runner_variables(),
        ))
        .map_err(|error| error.to_string())
        .and_then(|environment| {
            let inputs = environment.inputs.parse_into::<PlanInputs>();
            inputs.map_err(|error| error.to_string())
        });
        assert_eq!(parsed, Ok(plan.clone()));
    });
}

#[test]
fn run_inputs_parse_back_every_planned_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Ok(plan) = request.plan_shards() else {
            return Ok(());
        };
        let Ok(matrices) = plan.bounded_matrices() else {
            return Ok(());
        };
        for entry in matrices.values().flatten() {
            let shard = serde_json::to_string(entry)?;
            let inputs: ActionInputs =
                [(String::from("shard"), shard)].into_iter().collect();
            let parsed: RunInputs = inputs.parse_into()?;
            assert_eq!(&parsed.shard.0, entry);
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_run_without_a_shard_fails_naming_the_shard_input() {
    check!().with_type::<String>().for_each(|blank| {
        let blank = blank.chars().filter(|c| c.is_whitespace()).collect();
        let inputs: ActionInputs =
            [(String::from("shard"), blank)].into_iter().collect();
        let said = inputs
            .parse_into::<RunInputs>()
            .map_err(|error| format!("{:#}", eyre::Report::new(error)));
        assert!(said.is_err_and(|text| text.contains("shard")));
    });
}
