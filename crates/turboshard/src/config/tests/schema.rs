//! The JSON Schema says what the parser says.

use std::sync::LazyLock;

use bolero::check;
use schemars::schema_for;
use serde_json::{Value, json};

use super::support::CaseError;
use crate::config::RawConfig;

/// The compiled schema of the config.
static VALIDATOR: LazyLock<Option<jsonschema::Validator>> =
    LazyLock::new(|| {
        let schema = serde_json::to_value(schema_for!(RawConfig)).ok()?;
        jsonschema::validator_for(&schema).ok()
    });

/// A valid config with a capability of each kind, a capacity and a step.
fn base() -> Value {
    json!({
        "version": 1,
        "turbo": { "tasks": ["build"] },
        "pools": {
            "a": { "runs-on": "x", "capacity": { "runner-group": "g" } }
        },
        "profiles": { "p": ["a"] },
        "capabilities": {
            "c": { "setup": "$/x" },
            "s": { "steps": [{ "run": "echo" }] }
        }
    })
}

/// Each change to the valid config: where it lands and what it puts there.
const EDITS: [(&str, &str); 19] = [
    ("/turbo/tasks", "[]"),
    ("/pools", "{}"),
    ("/profiles/p", "[]"),
    ("/capabilities/s", r#"{ "steps": [] }"#),
    ("/capabilities/s/steps/0", "{}"),
    (
        "/capabilities/s/steps/0",
        r#"{ "run": "x", "uses": "$/y" }"#,
    ),
    (
        "/capabilities/s/steps/0",
        r#"{ "uses": "$/y", "shell": "bash" }"#,
    ),
    (
        "/capabilities/s/steps/0",
        r#"{ "run": "x", "with": { "a": "b" } }"#,
    ),
    ("/capabilities/c", r#"{ "host": true, "setup": "$/x" }"#),
    ("/capabilities/c", r#"{ "host": false, "setup": "$/x" }"#),
    ("/capabilities/c", r#"{ "host": false }"#),
    ("/capabilities/c", r#"{ "host": true, "after": ["s"] }"#),
    (
        "/capabilities/c",
        r#"{ "setup": "$/x", "steps": [{ "run": "x" }] }"#,
    ),
    (
        "/capabilities/c",
        r#"{ "setup": "$/x", "after": ["s"], "setup-seconds": 3 }"#,
    ),
    (
        "/pools/a/capacity",
        r#"{ "runner-group": "g", "repo-runners": true }"#,
    ),
    (
        "/pools/a/capacity",
        r#"{ "runner-group": "g", "repo-runners": false }"#,
    ),
    ("/pools/a/capacity", r#"{ "repo-runners": false }"#),
    ("/pools/a/capacity", r#"{ "repo-runners": true }"#),
    ("/pools/a", r#"{ "runs_on": "x" }"#),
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
            let mut config = base();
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
