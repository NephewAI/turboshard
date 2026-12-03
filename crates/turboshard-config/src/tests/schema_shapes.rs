//! The names and shapes of the schema's hand-written types.

use bolero::check;
use schemars::JsonSchema;
use serde_json::{Value, json};
use turboshard_plan::PoolName;

use super::support::CaseError;
use crate::{NonEmpty, RawConfig};

#[test]
fn the_schema_names_its_hand_written_types() {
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
            let named =
                ["ActionRef", "Capability", "Capacity", "Scalar", "Step"];
            assert!(named.iter().all(|name| defs.contains_key(*name)));
            assert_eq!(
                NonEmpty::<Vec<PoolName>>::schema_name(),
                Vec::<PoolName>::schema_name()
            );
            Ok::<(), CaseError>(())
        });
}

#[test]
fn the_schema_requires_what_loading_requires_and_stays_short() {
    check!()
        .with_generator(0..1usize)
        .exhaustive()
        .for_each(|_| {
            let schema =
                serde_json::to_value(RawConfig::generate_json_schema())?;
            assert_eq!(
                schema.pointer("/properties/pools/minProperties"),
                Some(&json!(1))
            );
            assert_eq!(
                schema
                    .pointer("/$defs/TurboSettings/properties/tasks/minItems"),
                Some(&json!(1))
            );
            let text = schema.to_string();
            assert!(!text.contains("\\n\\n"), "a description runs on");
            assert!(!text.contains("\"null\""), "an option allows null");
            Ok::<(), CaseError>(())
        });
}
