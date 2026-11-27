//! Properties of templates.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::context::{RunContext, ShardIndex, Vars};
use crate::names::{JobGroup, PoolName};
use crate::profile::ShardProfile;

/// A shard's facts, to render against.
#[derive(Debug, TypeGenerator)]
struct Shard {
    run: RunContext,
    vars: Vars,
    group: JobGroup,
    pool: PoolName,
    index: ShardIndex,
    profile: ShardProfile,
}

impl Shard {
    fn context(&self) -> TemplateContext<'_> {
        TemplateContext {
            run: &self.run,
            vars: &self.vars,
            group: &self.group,
            pool: &self.pool,
            index: self.index,
            profile: &self.profile,
        }
    }
}

#[test]
fn a_template_written_out_parses_back_to_one_that_renders_alike() {
    check!()
        .with_type::<(Template, Shard)>()
        .for_each(|(template, shard)| {
            let again = template.to_string().parse::<Template>();
            let ctx = shard.context();
            assert_eq!(
                again.map(|t| t.render(&ctx)),
                Ok(template.render(&ctx))
            );
        });
}

#[test]
fn any_text_that_parses_writes_out_and_parses_to_the_same_template() {
    check!().with_type::<String>().for_each(|raw| {
        let Ok(template) = raw.parse::<Template>() else {
            return;
        };
        assert_eq!(template.to_string().parse::<Template>(), Ok(template));
    });
}

#[test]
fn doubled_braces_render_as_single_ones_and_nothing_else_changes() {
    check!()
        .with_type::<(Vec<bool>, Shard)>()
        .for_each(|(braces, shard)| {
            let raw: String = braces
                .iter()
                .map(|open| if *open { "{{" } else { "}}" })
                .collect();
            let want: String = braces
                .iter()
                .map(|open| if *open { '{' } else { '}' })
                .collect();
            let rendered =
                raw.parse::<Template>().map(|t| t.render(&shard.context()));
            assert_eq!(rendered, Ok(Ok(Rendered(want))));
        });
}

#[test]
fn a_variable_missing_from_the_vars_input_fails_to_render() {
    check!().with_type::<(TemplateVariable, Shard)>().for_each(
        |(name, shard)| {
            let vars = Vars::new();
            let ctx = TemplateContext {
                vars: &vars,
                ..shard.context()
            };
            let raw = format!("x{{{name}}}");
            let rendered = raw.parse::<Template>().map(|t| t.render(&ctx));
            let unknown = TemplateError::Unknown {
                template: InputText(raw),
                name: name.clone(),
            };
            assert_eq!(rendered, Ok(Err(unknown)));
        },
    );
}

#[test]
fn the_built_in_variables_render_the_shards_own_values() {
    check!().with_type::<Shard>().for_each(|shard| {
        let raw = "{run_id}.{run_attempt}.{sha}.{event}.{group}.{pool}.{index}.{cpus}.{ram}.{concurrency}.{workers}";
        let Shard { run, group, pool, index, profile, .. } = shard;
        let want = format!(
            "{}.{}.{}.{}.{}.{}.{}.{}.{}.{}.{}",
            run.run_id.0,
            run.run_attempt.0,
            run.sha,
            run.event,
            group,
            pool,
            index.0,
            profile.cpus.0,
            profile.ram().0,
            profile.concurrency.0,
            profile.workers().0,
        );
        let ctx = shard.context();
        let rendered = raw.parse::<Template>().map(|t| t.render(&ctx));
        assert_eq!(rendered, Ok(Ok(Rendered(want))));
    });
}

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
                Condition::Skipped
            } else {
                Condition::Applies
            };
            assert_eq!(Rendered(text).condition(), want);
        });
}

#[test]
fn a_stray_brace_or_a_bad_name_fails_with_the_error_that_names_it() {
    check!().with_type::<Template>().for_each(|template| {
        let text = template.to_string();
        let stray = format!("{text}}}").parse::<Template>();
        assert!(matches!(stray, Err(TemplateError::Unmatched { .. })));
        let empty = format!("{text}{{}}").parse::<Template>();
        assert!(matches!(empty, Err(TemplateError::BadName { .. })));
        let odd = format!("{text}{{a b}}").parse::<Template>();
        assert!(matches!(odd, Err(TemplateError::BadName { .. })));
        let open = format!("{text}{{x").parse::<Template>();
        assert!(matches!(open, Err(TemplateError::Unclosed { .. })));
    });
}

#[test]
fn a_template_serializes_as_its_text_and_loads_back_alike() {
    check!()
        .with_type::<(Template, Shard)>()
        .for_each(|(template, shard)| {
            let json = serde_json::to_value(template).unwrap_or_default();
            assert_eq!(json.as_str(), Some(template.to_string().as_str()));
            let back = serde_json::from_value::<Template>(json).ok();
            let ctx = shard.context();
            assert_eq!(
                back.map(|t| t.render(&ctx)),
                Some(template.render(&ctx))
            );
        });
}

#[test]
fn the_schema_of_a_template_is_a_string() {
    check!().with_type::<u8>().for_each(|_| {
        let schema = schemars::schema_for!(Template);
        let json = serde_json::to_value(&schema).unwrap_or_default();
        assert_eq!(
            json.get("type").and_then(serde_json::Value::as_str),
            Some("string")
        );
        assert_eq!(Template::schema_name(), "Template");
    });
}
