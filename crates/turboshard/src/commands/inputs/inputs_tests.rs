//! Properties of the `plan` and `run` input structs when they are read from the
//! runner's variables.

pub(crate) mod helpers;

use std::collections::BTreeMap;

use bolero::check;
use turboshard_plan::{
    LeftOutput, OutputBytes, PlanRequest, RoutedOutputs, RunAttempt,
};

use super::{PlanInputs, RunInputs};
use crate::environment::{ActionInputs, ProcessEnvironment};
use crate::lib_tests::helpers::CaseError;
use crate::lib_tests::helpers::hosted_step_variables;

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
    let generated = check!().with_type::<(PlanRequest, BTreeMap<u8, u8>)>();
    generated.for_each(|(request, context)| {
        let Ok(plan) = request.plan_shards() else {
            return Ok(());
        };
        let (attempt, none) = (RunAttempt(1), OutputBytes(0));
        let routed = plan.route_outputs(attempt, LeftOutput::Omitted, none);
        let Ok(RoutedOutputs { matrices, .. }) = routed else {
            return Ok(());
        };
        for entry in matrices.values().flatten() {
            let given = serde_json::to_string(context)?;
            let shard = serde_json::to_string(entry)?;
            let named = [("shard", shard), ("needs-context", given.clone())];
            let inputs: ActionInputs = named
                .into_iter()
                .chain([("vars-context", given)])
                .map(|(name, text)| (String::from(name), text))
                .collect();
            let parsed: RunInputs = inputs.parse_into()?;
            let json = serde_json::to_value(context)?;
            assert_eq!(&parsed.shard.0, entry);
            assert_eq!(parsed.needs_context.map(|c| c.0), Some(json.clone()));
            assert_eq!(parsed.vars_context.map(|c| c.0), Some(json));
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
