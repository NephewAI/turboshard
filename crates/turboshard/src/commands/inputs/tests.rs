pub(crate) mod support;

use bolero::check;
use turboshard_plan::{Max, PlanRequest};

use self::support::CaseError;
use super::{PlanInputs, RunInputs};
use crate::environment::{Environment, InputName, InputValue, Inputs};

#[test]
fn plan_inputs_parse_back_from_the_runners_variables() {
    check!().with_type::<PlanInputs>().for_each(|plan| {
        let parsed = Environment::from_pairs(plan.variables())
            .map_err(|error| error.to_string())
            .and_then(|environment| {
                let inputs = environment.inputs.parse::<PlanInputs>();
                inputs.map_err(|error| error.to_string())
            });
        assert_eq!(parsed, Ok(plan.clone()));
    });
}

#[test]
fn run_inputs_parse_back_every_planned_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Ok(plan) = request.plan() else {
            return Ok(());
        };
        let Ok(matrices) = plan.matrices() else {
            return Ok(());
        };
        for entry in matrices.values().flatten() {
            let shard = serde_json::to_string(entry)?;
            let inputs: Inputs =
                [(InputName::from("shard"), InputValue::from(shard))]
                    .into_iter()
                    .collect();
            let parsed: RunInputs = inputs.parse()?;
            assert_eq!(&parsed.shard.0, entry);
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_max_outside_one_to_256_fails_as_it_does_in_the_config() {
    check!().with_type::<u32>().for_each(|number| {
        let inputs: Inputs =
            [(InputName::from("max"), InputValue::from(number.to_string()))]
                .into_iter()
                .collect();
        let parsed = inputs.parse::<PlanInputs>();
        let direct = number.to_string().parse::<Max>();
        match (parsed, direct) {
            (Ok(plan), Ok(max)) => assert_eq!(plan.max, Some(max)),
            (Err(input), Err(max)) => {
                assert!(format!("{input:?}").contains(&max.to_string()));
            }
            (parsed, direct) => assert_eq!(parsed.is_ok(), direct.is_ok()),
        }
    });
}
