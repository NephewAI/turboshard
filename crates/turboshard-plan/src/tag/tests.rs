//! Properties of tags.

use bolero::check;

use super::*;

#[test]
fn a_tag_prints_as_the_text_that_parses_back_to_it() {
    check!().with_type::<TaskTag>().for_each(|tag| {
        let Ok(again) = tag.to_string().parse::<TaskTag>();
        assert_eq!(&again, tag);
    });
}

#[test]
fn a_tag_with_a_prefix_is_never_read_as_another_kind() {
    check!()
        .with_type::<(TaskTag, TaskTag)>()
        .for_each(|(first, second)| {
            let Ok(read) = first.to_string().parse::<TaskTag>();
            let same_kind =
                std::mem::discriminant(first) == std::mem::discriminant(&read);
            assert!(same_kind);
            assert_eq!(
                first == second,
                first.to_string() == second.to_string()
            );
        });
}

#[test]
fn a_tag_serializes_as_a_string() {
    check!().with_type::<TaskTag>().for_each(|tag| {
        let json = serde_json::to_value(tag).unwrap_or_default();
        assert_eq!(json.as_str(), Some(tag.to_string().as_str()));
        assert_eq!(
            serde_json::from_value::<TaskTag>(json).ok().as_ref(),
            Some(tag)
        );
    });
}
