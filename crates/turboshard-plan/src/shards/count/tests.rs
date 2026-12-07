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
