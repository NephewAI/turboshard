//! Property tests for task ids and tasks.

use std::collections::BTreeMap;

use bolero::check;

use super::*;

#[test]
fn an_id_prints_as_package_hash_task_and_matches_turbos_and_serializes() {
    check!().with_type::<TaskKey>().for_each(|key| {
        let text = key.to_string();
        assert_eq!(text, format!("{}#{}", key.package, key.task));
        assert_eq!(text.parse::<TaskKey>().ok().as_ref(), Some(key));
        let id = turborepo_task_id::TaskId::from(key);
        assert_eq!(id.to_string(), text);
        assert_eq!(&TaskKey::from(&id), key);
        let json = serde_json::to_value(key).unwrap_or_default();
        assert_eq!(json.as_str(), Some(text.as_str()));
        assert_eq!(
            serde_json::from_value::<TaskKey>(json).ok().as_ref(),
            Some(key)
        );
    });
}

#[test]
fn a_string_is_an_id_exactly_when_it_has_a_package_before_the_hash() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(left, right)| {
            let texts = [left.clone(), format!("{left}#{right}")];
            let texts = texts.iter();
            texts.for_each(|text| {
                let parsed = text.parse::<TaskKey>();
                let split = text.split_once('#');
                assert_eq!(
                    parsed.is_ok(),
                    split.is_some_and(|(package, _)| !package.is_empty())
                );
                if let Err(error) = parsed {
                    assert!(error.to_string().contains(text.as_str()));
                }
            });
        });
}

/// Keeps the first eight characters of `text`.
fn first_eight(text: &str) -> String {
    text.chars().take(8).collect()
}

#[test]
fn parts_keep_eight_characters_of_each_hash() {
    check!()
        .with_type::<(String, Option<String>, String)>()
        .for_each(|(global, external, definition)| {
            let parts = TaskHashParts::from_full_hashes(
                global,
                global,
                external.as_deref(),
                definition,
                std::iter::empty(),
            );
            assert_eq!(parts.global.0, first_eight(global));
            assert_eq!(parts.global_inputs.0, first_eight(global));
            let external = external.as_deref().map(first_eight);
            assert_eq!(parts.external.map(|hash| hash.0), external);
            assert_eq!(parts.definition.0, first_eight(definition));
        });
}

#[test]
fn parts_keep_the_name_and_eight_characters_of_each_env_pair() {
    check!()
        .with_type::<(Vec<(String, String)>, Vec<String>)>()
        .for_each(|(vars, junk)| {
            let joined =
                vars.iter().map(|(name, hash)| format!("{name}={hash}"));
            let env: Vec<String> = joined.chain(junk.iter().cloned()).collect();
            let pairs = env.iter().map(String::as_str);
            let parts =
                TaskHashParts::from_full_hashes("", "", None, "", pairs);
            let named: BTreeMap<_, _> = env
                .iter()
                .filter_map(|pair| pair.split_once('='))
                .map(|(name, hash)| (name, first_eight(hash)))
                .collect();
            let stored: BTreeMap<_, _> = parts
                .env
                .iter()
                .map(|(name, hash)| (name.0.as_str(), hash.0.clone()))
                .collect();
            assert_eq!(stored, named);
        });
}
