//! Properties of templates read from text and written back.

use bolero::check;
use schemars::JsonSchema;

use super::support::ShardFacts;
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
            assert_eq!(Rendered(text).as_condition(), want);
        });
}

#[test]
fn a_stray_brace_or_a_bad_name_fails_with_the_error_that_names_it() {
    check!().with_type::<ShardTemplate>().for_each(|template| {
        let text = template.to_string();
        let named = |raw: &str| InputText::from(raw);
        let bad_name = |raw: &str| match raw.parse::<ShardTemplate>() {
            Err(TemplateError::BadName { template, .. }) => Some(template),
            _ => None,
        };
        let raw = format!("{text}}}");
        let want = TemplateError::Unmatched {
            template: named(&raw),
        };
        assert_eq!(raw.parse::<ShardTemplate>(), Err(want));
        let raw = format!("{text}{{}}");
        assert_eq!(bad_name(&raw), Some(named(&raw)));
        let raw = format!("{text}{{a b}}");
        assert_eq!(bad_name(&raw), Some(named(&raw)));
        let raw = format!("{text}{{x");
        let want = TemplateError::Unclosed {
            template: named(&raw),
        };
        assert_eq!(raw.parse::<ShardTemplate>(), Err(want));
    });
}

#[test]
fn a_template_serializes_as_its_text_and_loads_back_alike() {
    check!()
        .with_type::<(ShardTemplate, ShardFacts)>()
        .for_each(|(template, shard)| {
            let json = serde_json::to_value(template).unwrap_or_default();
            assert_eq!(json.as_str(), Some(template.to_string().as_str()));
            let back = serde_json::from_value::<ShardTemplate>(json).ok();
            let ctx = shard.template_context();
            assert_eq!(
                back.map(|t| t.render_shard(&ctx)),
                Some(template.render_shard(&ctx))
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
