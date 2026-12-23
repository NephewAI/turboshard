//! Property tests for the root manifest as a script runner uses it.

use bolero::check;
use serde_json::Map;

use super::*;

/// Fields of a manifest with their values.
type Fields = Vec<(String, u8)>;

/// Builds a manifest of the fields that are no dependency lists.
fn build_manifest(fields: &Fields) -> Value {
    let kept = fields
        .iter()
        .filter(|(name, _)| !DEPENDENCY_LISTS.contains(&name.as_str()))
        .map(|(name, value)| (name.clone(), Value::from(*value)));
    Value::Object(kept.collect::<Map<String, Value>>())
}

#[test]
fn a_dependency_list_changes_nothing() {
    check!().with_type::<(Fields, [Option<u8>; 4])>().for_each(
        |(fields, lists)| {
            let bare = build_manifest(fields);
            let mut listed = bare.clone();
            for (name, value) in DEPENDENCY_LISTS.iter().zip(lists) {
                if let Some(value) = value {
                    listed[name] = serde_json::json!({ "x": value });
                }
            }
            let parsed = RunnerManifest::parse_manifest(&listed.to_string());
            assert!(parsed.is_some());
            assert_eq!(
                parsed,
                RunnerManifest::parse_manifest(&bare.to_string())
            );
        },
    );
}

#[test]
fn any_other_field_changes_the_manifest() {
    check!()
        .with_type::<(Fields, Fields)>()
        .for_each(|(before, after)| {
            let before = build_manifest(before).to_string();
            let after = build_manifest(after).to_string();
            assert_eq!(
                RunnerManifest::parse_manifest(&before)
                    == RunnerManifest::parse_manifest(&after),
                before == after
            );
        });
}

#[test]
fn text_that_is_no_object_is_no_manifest() {
    check!().with_type::<String>().for_each(|text| {
        let object = serde_json::from_str::<Value>(text)
            .is_ok_and(|parsed| parsed.is_object());
        assert_eq!(RunnerManifest::parse_manifest(text).is_some(), object);
    });
}
