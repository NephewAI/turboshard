//! Property tests for task ids and tasks.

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
