//! The properties of the names and shapes of the schema types that are written
//! by hand.

use bolero::check;
use serde_json::{Value, json};

use super::helpers::config_cases::CaseError;
use crate::RawConfig;

/// The names of the types that the schema defines in its definitions.
const NAMED_DEFS: [&str; 6] = [
    "ActionRef",
    "Capability",
    "Capacity",
    "MustBeTrue",
    "Scalar",
    "Step",
];

#[test]
fn the_schema_names_and_requires_what_loading_does_and_stays_short() {
    check!()
        .with_generator(0..1usize)
        .exhaustive()
        .for_each(|_| {
            let schema =
                serde_json::to_value(RawConfig::generate_json_schema())?;
            let defs = schema
                .get("$defs")
                .and_then(Value::as_object)
                .ok_or(CaseError::Missing)?;
            assert!(NAMED_DEFS.iter().all(|name| defs.contains_key(*name)));
            assert_eq!(
                schema.pointer("/properties/pools/minProperties"),
                Some(&json!(1))
            );
            assert_eq!(
                schema.pointer("/properties/tasks/minItems"),
                Some(&json!(1))
            );
            let text = schema.to_string();
            assert!(!text.contains("\\n\\n"), "a description runs on");
            assert!(!text.contains("\"null\""), "an option allows null");
            Ok::<(), CaseError>(())
        });
}
