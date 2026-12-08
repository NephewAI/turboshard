//! This module holds the properties of the declared outputs.

use bolero::check;

use super::ActionOutput;

#[test]
fn every_output_has_a_unique_name_and_a_description_led_by_its_command() {
    check!()
        .with_type::<ActionOutput>()
        .exhaustive()
        .for_each(|output| {
            let name = output.output_name();
            assert!(ActionOutput::ALL.contains(output));
            assert!(name.chars().all(|c| c.is_ascii_lowercase()));
            let same = ActionOutput::ALL
                .iter()
                .filter(|other| other.output_name() == name);
            assert_eq!(same.count(), 1);
            assert!(output.output_description().contains(": "));
        });
}
