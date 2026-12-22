//! Property tests for the hazards of a trace.

use bolero::check;

use super::*;

#[test]
fn a_description_spells_out_the_first_hazards_and_counts_the_rest() {
    check!().with_type::<(Trace, Vec<Hazard>)>().for_each(
        |(trace, hazards)| {
            let recorded = RecordedTrace {
                trace: trace.clone(),
                hazards: hazards.clone(),
            };
            let mut wanted: Vec<String> = hazards
                .iter()
                .take(8)
                .map(|hazard| format!("{hazard:?}"))
                .collect();
            if hazards.len() > 8 {
                wanted
                    .push(format!("{} more", hazards.len().saturating_sub(8)));
            }
            assert_eq!(recorded.describe_hazards(), wanted.join(", "));
        },
    );
}
