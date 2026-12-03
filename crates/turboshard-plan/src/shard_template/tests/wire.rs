//! Properties of templates read from text and written back.

use bolero::check;
use schemars::JsonSchema;

use super::*;

#[test]
fn only_empty_and_false_skip_an_overlay() {
    check!()
        .with_type::<(u8, Rendered)>()
        .for_each(|(pick, other)| {
            let (text, skipped) = match pick % 5 {
                0 => (String::new(), true),
                1 => ("false".to_owned(), true),
                2 => ("  false ".to_owned(), true),
                3 => ("False".to_owned(), false),
                _ => (format!("{}x", other.0), false),
            };
            let want = if skipped {
                OverlayCondition::Skipped
            } else {
                OverlayCondition::Applies
            };
            assert_eq!(OverlayCondition::from(&Rendered(text)), want);
        });
}

#[test]
fn a_stray_brace_or_a_bad_name_fails_naming_the_template() {
    check!().with_type::<ShardTemplate>().for_each(|template| {
        let text = template.to_string();
        let malformed = |tail: &str| {
            let raw = format!("{text}{tail}");
            match raw.parse::<ShardTemplate>() {
                Err(TemplateError::Malformed { template, .. }) => {
                    template == InputText::from(raw.as_str())
                }
                _ => false,
            }
        };
        assert!(
            ["}", "{}", "{a b}", "{x"]
                .iter()
                .all(|tail| malformed(tail))
        );
    });
}

#[test]
fn the_schema_of_a_template_is_a_string() {
    check!().with_type::<u8>().for_each(|_| {
        let schema = schemars::schema_for!(ShardTemplate);
        let json = serde_json::to_value(&schema).unwrap_or_default();
        assert_eq!(
            json.get("type").and_then(serde_json::Value::as_str),
            Some("string")
        );
        assert_eq!(ShardTemplate::schema_name(), "Template");
    });
}
