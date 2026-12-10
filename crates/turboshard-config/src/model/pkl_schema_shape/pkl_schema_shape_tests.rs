//! The properties of the Pkl schema shaping.

use bolero::{TypeGenerator, check};

use super::*;

/// The `type` that a schema alternative declares.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum AlternativeType {
    Object,
    Text,
    Unstated,
}

impl AlternativeType {
    /// Builds an alternative with one property `a` that declares this `type`.
    fn as_alternative(self) -> Value {
        let kind = match self {
            Self::Object => Some("object"),
            Self::Text => Some("string"),
            Self::Unstated => None,
        };
        let base = json!({ "properties": { "a": {} } });
        let typed = kind.map(|kind| json!({ "type": kind }));
        let parts = [Some(base), typed].into_iter().flatten();
        Value::Object(
            parts
                .filter_map(|part| part.as_object().cloned())
                .flatten()
                .collect(),
        )
    }
}

#[test]
fn a_choice_merges_into_one_object_exactly_when_every_alternative_is_one() {
    check!()
        .with_type::<AlternativeType>()
        .exhaustive()
        .for_each(|kind| {
            let first = kind.as_alternative();
            let second = json!({ "type": "object", "properties": { "b": {} } });
            let mut schema =
                Schema::try_from(json!({ "oneOf": [first, second] }))
                    .unwrap_or_default();
            PklSchemaShape.transform(&mut schema);
            let merged = schema.get("oneOf").is_none();
            assert_eq!(merged, matches!(kind, AlternativeType::Object));
            let keys = schema
                .get("properties")
                .and_then(Value::as_object)
                .map(|properties| properties.keys().cloned().collect());
            assert_eq!(
                keys,
                merged.then(|| vec!["a".to_owned(), "b".to_owned()])
            );
        });
}

#[test]
fn a_choice_inside_an_alternative_adds_its_keys_to_the_merged_object() {
    check!()
        .with_type::<bool>()
        .exhaustive()
        .for_each(|nested| {
            let inner = json!({ "type": "object", "properties": { "b": {} } });
            let mut first =
                json!({ "type": "object", "properties": { "a": {} } });
            if *nested {
                first["anyOf"] = json!([inner]);
            }
            let second = json!({ "type": "object", "properties": { "c": {} } });
            let mut schema =
                Schema::try_from(json!({ "oneOf": [first, second] }))
                    .unwrap_or_default();
            PklSchemaShape.transform(&mut schema);
            let keys: Option<Vec<String>> = schema
                .get("properties")
                .and_then(Value::as_object)
                .map(|properties| properties.keys().cloned().collect());
            let wanted: &[&str] = if *nested {
                &["a", "b", "c"]
            } else {
                &["a", "c"]
            };
            assert_eq!(
                keys,
                Some(wanted.iter().map(|k| (*k).to_owned()).collect())
            );
        });
}

#[test]
fn a_lone_property_takes_its_alternatives_description_and_several_do_not() {
    check!()
        .with_generator(1..4usize)
        .exhaustive()
        .for_each(|count| {
            let properties: Map<String, Value> = (0..*count)
                .map(|at| (format!("key{at}"), json!({})))
                .collect();
            let first = json!({
                "type": "object",
                "description": "note",
                "properties": properties,
            });
            let second =
                json!({ "type": "object", "properties": { "other": {} } });
            let mut schema =
                Schema::try_from(json!({ "oneOf": [first, second] }))
                    .unwrap_or_default();
            PklSchemaShape.transform(&mut schema);
            let described = schema
                .get("properties")
                .and_then(|merged| merged.get("key0"))
                .and_then(|key| key.get("description"));
            assert_eq!(described.is_some(), *count == 1);
        });
}
