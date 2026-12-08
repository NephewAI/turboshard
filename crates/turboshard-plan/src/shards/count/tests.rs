//! Property tests for the shard count's text.

use bolero::check;

use super::*;

#[test]
fn a_shard_count_reads_back_from_its_text_whether_parsed_or_deserialized() {
    check!().with_type::<ShardCount>().for_each(|count| {
        let text = count.to_string();
        assert_eq!(text.parse::<ShardCount>().as_ref(), Ok(count));
        let value = serde_json::Value::String(text);
        let read = serde_json::from_value::<ShardCount>(value).ok();
        assert_eq!(read.as_ref(), Some(count));
    });
}

#[test]
fn any_text_is_a_count_exactly_when_it_is_a_word_or_a_runner_number() {
    check!().with_type::<String>().for_each(|raw| {
        let parsed = raw.parse::<ShardCount>();
        let word = ["auto", "per-task"].contains(&raw.as_str());
        let number = raw.parse::<MaxRunners>().is_ok();
        assert_eq!(parsed.is_ok(), word || number, "{raw:?}");
        assert!(
            parsed.is_err()
                || parsed
                    .as_ref()
                    .map(ToString::to_string)
                    .ok()
                    .as_deref()
                    .and_then(|text| text.parse::<ShardCount>().ok())
                    == parsed.ok()
        );
    });
}
