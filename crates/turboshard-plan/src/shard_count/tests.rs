//! Properties of the shard count's text.

use bolero::check;

use super::*;

#[test]
fn a_shard_count_reads_back_from_its_text() {
    check!().with_type::<ShardCount>().for_each(|count| {
        assert_eq!(count.to_string().parse::<ShardCount>().as_ref(), Ok(count));
    });
}

#[test]
fn a_number_reads_as_a_fixed_count_exactly_when_it_is_a_max() {
    check!().with_type::<u32>().for_each(|number| {
        let text = number.to_string();
        let count = text.parse::<ShardCount>().ok();
        let max = text.parse::<MaxRunners>().ok().map(ShardCount::Fixed);
        assert_eq!(count, max);
    });
}

#[test]
fn deserializing_reads_the_same_text_as_parsing() {
    check!().with_type::<u32>().for_each(|number| {
        let text = number.to_string();
        let value = serde_json::Value::String(text.clone());
        let read = serde_json::from_value::<ShardCount>(value).ok();
        assert_eq!(read, text.parse::<ShardCount>().ok());
    });
}
