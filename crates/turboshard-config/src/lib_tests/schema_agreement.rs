//! The properties of the generated JSON Schema: its agreement and its shapes.

use bolero::check;
use serde_json::{Value, json};
use std::sync::LazyLock;

use super::helpers::config_cases::{CaseError, build_base_config};
use crate::RawConfig;

/// The config's JSON Schema, compiled into a validator.
static VALIDATOR: LazyLock<Option<jsonschema::Validator>> =
    LazyLock::new(|| {
        let schema =
            serde_json::to_value(RawConfig::generate_json_schema()).ok()?;
        jsonschema::validator_for(&schema).ok()
    });

/// Changes to the valid base config, each given as a JSON pointer and the JSON
/// text to put there.
const EDITS: [(&str, &str); 25] = [
    (
        "/batch",
        r#"{"l":{"run":"x {dirs}","format":"checkstyle","fail-on":"warning"}}"#,
    ),
    (
        "/batch",
        r#"{"l":{"run":"x {dirs}","format":"checkstyle","fail-on":"info"}}"#,
    ),
    (
        "/batch",
        r#"{"l":{"run":"x {dirs}","format":"checkstyle","tail":"t"}}"#,
    ),
    ("/batch", r#"{"l":{"run":"x {dirs}"}}"#),
    (
        "/batch",
        r#"{"l":{"run":"x {dirs}","format":"checkstyle","max-members":0}}"#,
    ),
    (
        "/plan-hooks/h",
        r#"{ "steps": [{ "run": "x" }], "post": [{ "run": "y" }] }"#,
    ),
    ("/plan-hooks/h", r#"{ "steps": [] }"#),
    (
        "/plan-hooks/h",
        r#"{ "steps": [{ "run": "x" }], "after": ["s"] }"#,
    ),
    (
        "/pools/a/capacity",
        r#"{ "runner-group": "g", "token-from": "h.t" }"#,
    ),
    (
        "/pools/a/capacity",
        r#"{ "runner-group": "g", "token-from": "h" }"#,
    ),
    (
        "/capabilities/c",
        r#"{ "steps": [{ "uses": "actions/cache@v4" }] }"#,
    ),
    (
        "/capabilities/s/steps/0",
        r#"{ "uses": "$/y", "with": { "a": ["b"] } }"#,
    ),
    ("/miss-limit", r#"{ "most": 50, "except": ["lint"] }"#),
    ("/miss-limit", r#"{ "except": ["lint"] }"#),
    ("/tasks", "[]"),
    ("/pools", "{}"),
    ("/profiles/p", "[]"),
    ("/capabilities/s", r#"{ "steps": [] }"#),
    (
        "/capabilities/c",
        r#"{ "host": false, "steps": [{ "uses": "$/x" }] }"#,
    ),
    (
        "/capabilities/c",
        r#"{ "steps": [{ "run": "x" }], "after": ["s"], "setup-seconds": 3 }"#,
    ),
    (
        "/capabilities/c",
        r#"{ "steps": [{ "run": "x" }], "post": [{ "run": "x" }] }"#,
    ),
    (
        "/pools/a/capacity",
        r#"{ "runner-group": "g", "repo-runners": false }"#,
    ),
    ("/pools/a", r#"{ "runs_on": "x" }"#),
    ("/capabilities/c", r#"{ "host": false }"#),
    ("/pools/a/capacity", r#"{ "repo-runners": false }"#),
];

/// Changes that the schema allows but loading refuses, because they need
/// exactly one of two keys.
const LEFT_TO_LOADING: [(&str, &str); 9] = [
    (
        "/batch",
        r#"{ "l": { "run": "x", "format": "checkstyle" } }"#,
    ),
    (
        "/batch",
        r#"{"l":{"run":"x {dirs}","format":"checkstyle","script":""}}"#,
    ),
    ("/capabilities/s/steps/0", "{}"),
    (
        "/capabilities/s/steps/0",
        r#"{ "run": "x", "uses": "$/y" }"#,
    ),
    ("/capabilities/s/steps/0", r#"{ "run": "x", "bogus": 1 }"#),
    (
        "/capabilities/s/steps/0",
        r#"{ "uses": "$/y", "shell": "bash" }"#,
    ),
    (
        "/capabilities/s/steps/0",
        r#"{ "run": "x", "with": { "a": "b" } }"#,
    ),
    (
        "/capabilities/c",
        r#"{ "host": true, "steps": [{ "uses": "$/x" }] }"#,
    ),
    (
        "/pools/a/capacity",
        r#"{ "runner-group": "g", "repo-runners": true }"#,
    ),
];

#[test]
fn every_config_validates_against_the_json_schema() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let validator = VALIDATOR.as_ref().ok_or(CaseError::Missing)?;
        let instance = serde_json::to_value(raw)?;
        let errors: Vec<String> = validator
            .iter_errors(&instance)
            .map(|error| format!("{error} at {}", error.instance_path))
            .collect();
        assert!(errors.is_empty(), "{errors:?} in {instance}");
        Ok::<(), CaseError>(())
    });
}

#[test]
fn the_schema_and_the_parser_accept_and_refuse_the_same_edits() {
    check!()
        .with_generator(0..EDITS.len())
        .exhaustive()
        .for_each(|index| {
            let validator = VALIDATOR.as_ref().ok_or(CaseError::Missing)?;
            let (at, text) = EDITS.get(*index).ok_or(CaseError::Missing)?;
            let mut config = build_base_config();
            let slot = config.pointer_mut(at).ok_or(CaseError::Missing)?;
            *slot = serde_json::from_str(text)?;
            let parsed = serde_json::from_value::<RawConfig>(config.clone());
            assert_eq!(
                validator.is_valid(&config),
                parsed.is_ok(),
                "{at} {text}: {parsed:?}"
            );
            Ok::<(), CaseError>(())
        });
}

#[test]
fn the_schema_leaves_exclusive_keys_to_loading_which_refuses_them() {
    check!()
        .with_generator(0..LEFT_TO_LOADING.len())
        .exhaustive()
        .for_each(|index| {
            let validator = VALIDATOR.as_ref().ok_or(CaseError::Missing)?;
            let (at, text) =
                LEFT_TO_LOADING.get(*index).ok_or(CaseError::Missing)?;
            let mut config = build_base_config();
            let slot = config.pointer_mut(at).ok_or(CaseError::Missing)?;
            *slot = serde_json::from_str(text)?;
            assert!(validator.is_valid(&config), "{at} {text}");
            assert!(
                serde_json::from_value::<RawConfig>(config).is_err(),
                "{at} {text}"
            );
            Ok::<(), CaseError>(())
        });
}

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
