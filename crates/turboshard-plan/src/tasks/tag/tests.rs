//! Property tests for tags.

use bolero::check;

use super::*;

#[test]
fn a_tag_prints_as_the_text_that_parses_back_and_serializes_as_a_string() {
    check!().with_type::<TaskTag>().for_each(|tag| {
        let Ok(again) = tag.to_string().parse::<TaskTag>();
        assert_eq!(&again, tag);
        assert_eq!(&TaskTag::from(tag.to_string()), tag);
        let json = serde_json::to_value(tag).unwrap_or_default();
        assert_eq!(json.as_str(), Some(tag.to_string().as_str()));
        assert_eq!(
            serde_json::from_value::<TaskTag>(json).ok().as_ref(),
            Some(tag)
        );
    });
}

#[test]
fn any_text_is_a_tag_that_prints_as_that_text() {
    check!().with_type::<String>().for_each(|raw| {
        let Ok(tag) = raw.parse::<TaskTag>();
        assert_eq!(&tag.to_string(), raw);
    });
}
