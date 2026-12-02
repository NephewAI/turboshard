pub(crate) mod support;

use bolero::check;
use turboshard_plan::{MaxRunners, PlanRequest, ShardCount, TaskSample};

use super::flag::SampleEvery;
use super::lines::LineNumber;
use super::{PlanInputs, RunInputs};
use crate::environment::{ActionInputs, ProcessEnvironment};
use crate::tests::support::CaseError;
use crate::tests::support::hosted_step_variables;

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
fn a_max_outside_one_to_256_fails_as_it_does_in_the_config() {
    check!().with_type::<u32>().for_each(|number| {
        let inputs: ActionInputs = [(String::from("max"), number.to_string())]
            .into_iter()
            .collect();
        let parsed = inputs.parse_into::<PlanInputs>();
        let direct = number.to_string().parse::<MaxRunners>();
        match (parsed, direct) {
            (Ok(plan), Ok(max)) => assert_eq!(plan.max, Some(max)),
            (Err(input), Err(max)) => {
                assert!(format!("{input:?}").contains(&max.to_string()));
            }
            (parsed, direct) => assert_eq!(parsed.is_ok(), direct.is_ok()),
        }
    });
}

#[test]
fn a_line_number_reads_as_its_digits() {
    check!().with_type::<usize>().for_each(|number| {
        assert_eq!(LineNumber(*number).to_string(), number.to_string());
    });
}

#[test]
fn a_sample_of_zero_keeps_all_and_any_other_keeps_every_nth() {
    check!()
        .with_generator(0..1000_u32)
        .exhaustive()
        .for_each(|every| {
            let sample = TaskSample::from(SampleEvery(*every));
            assert_eq!(sample == TaskSample::All, *every == 0);
            let shown = format!("{sample:?}");
            assert_eq!(
                shown.contains(&every.to_string()),
                *every != 0,
                "{shown}"
            );
        });
}

#[test]
fn a_scope_or_shards_value_that_is_not_listed_fails() {
    check!().with_type::<u32>().for_each(|number| {
        let text = number.to_string();
        let scope: ActionInputs = [(String::from("scope"), text.clone())]
            .into_iter()
            .collect();
        assert!(scope.parse_into::<PlanInputs>().is_err());
        let shards: ActionInputs = [(String::from("shards"), text.clone())]
            .into_iter()
            .collect();
        let parsed = shards.parse_into::<PlanInputs>().map(|plan| plan.shards);
        assert_eq!(parsed.is_ok(), text.parse::<ShardCount>().is_ok());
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
            .map_err(|error| error.to_string());
        assert!(said.is_err_and(|text| text.contains("shard")));
    });
}
