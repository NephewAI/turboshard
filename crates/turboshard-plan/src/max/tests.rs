//! Properties of the max.

use bolero::check;

use super::*;

#[test]
fn a_max_parses_exactly_the_text_u16_reads_as_1_to_256() {
    check!().with_type::<String>().for_each(|text| {
        let wanted = text.parse::<u16>().is_ok_and(|n| (1..=256).contains(&n));
        assert_eq!(text.parse::<MaxRunners>().is_ok(), wanted);
    });
}

#[test]
fn every_whole_number_from_1_to_256_parses_and_none_past_it() {
    check!().with_type::<u32>().for_each(|number| {
        let parsed = number.to_string().parse::<MaxRunners>();
        assert_eq!(parsed.is_ok(), (1..=256).contains(number));
    });
}

#[test]
fn a_max_reads_the_same_from_a_number_and_from_text() {
    check!().with_type::<i32>().for_each(|number| {
        let from_number =
            serde_json::from_value::<MaxRunners>((*number).into());
        let from_text =
            serde_json::from_value::<MaxRunners>(number.to_string().into());
        assert_eq!(from_number.is_ok(), from_text.is_ok());
        assert_eq!(from_number.ok(), from_text.ok());
    });
}

#[test]
fn a_max_serializes_back_to_itself() {
    check!().with_type::<MaxRunners>().for_each(|max| {
        let json = serde_json::to_value(max);
        assert_eq!(
            json.and_then(serde_json::from_value::<MaxRunners>).ok(),
            Some(*max)
        );
    });
}

#[test]
fn a_fraction_never_loads_as_a_max() {
    check!().with_type::<f64>().for_each(|number| {
        let Some(json) = serde_json::Number::from_f64(*number) else {
            return;
        };
        let loaded = serde_json::from_value::<MaxRunners>(json.into());
        assert_eq!(
            loaded.is_ok(),
            number.fract() == 0.0 && (1.0..=256.0).contains(number)
        );
    });
}

#[test]
fn a_max_prints_its_number() {
    check!().with_type::<MaxRunners>().for_each(|max| {
        assert_eq!(max.to_string(), max.as_count().to_string());
    });
}
