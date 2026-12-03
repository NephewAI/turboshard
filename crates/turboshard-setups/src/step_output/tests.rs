//! Properties of the step outputs a run passes on.

use bolero::check;

use super::StepOutput;
use crate::capability_scope::StepMap;

#[test]
fn every_step_output_is_named_by_its_step_id_and_name_in_id_then_name_order() {
    check!().with_type::<StepMap>().for_each(|steps| {
        let expected: Vec<(String, String)> = steps
            .iter()
            .flat_map(|(id, record)| {
                record.outputs.iter().map(move |(name, value)| {
                    (format!("{id}-{name}"), value.clone())
                })
            })
            .collect();
        let actual: Vec<(String, String)> = StepOutput::from_steps(steps)
            .into_iter()
            .map(|output| (output.name, output.value))
            .collect();
        assert_eq!(actual, expected);
    });
}
