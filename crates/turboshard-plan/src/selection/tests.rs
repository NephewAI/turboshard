//! Properties of the select rules.

use bolero::check;

use super::*;

#[test]
fn the_select_rules_serialize_back_to_themselves() {
    check!()
        .with_type::<SelectSettings>()
        .for_each(|selection| {
            let json = serde_json::to_string(selection).unwrap_or_default();
            assert_eq!(
                serde_json::from_str::<SelectSettings>(&json).ok().as_ref(),
                Some(selection)
            );
        });
}

#[test]
fn a_missing_key_takes_its_default_and_an_unknown_key_fails() {
    check!()
        .with_type::<(SelectRun, UncacheableRule)>()
        .for_each(|(run, rule)| {
            let only_run = serde_json::json!({ "run": run });
            let loaded = serde_json::from_value::<SelectSettings>(only_run)
                .unwrap_or_default();
            assert_eq!(
                loaded,
                SelectSettings {
                    run: *run,
                    ..SelectSettings::default()
                }
            );
            let only_rule = serde_json::json!({ "uncacheable": rule });
            let loaded = serde_json::from_value::<SelectSettings>(only_rule)
                .unwrap_or_default();
            assert_eq!(
                loaded,
                SelectSettings {
                    uncacheable: *rule,
                    ..SelectSettings::default()
                }
            );
            assert!(
                serde_json::from_value::<SelectSettings>(
                    serde_json::json!({ "runs": "all" })
                )
                .is_err()
            );
        });
}
