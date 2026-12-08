//! Property tests for rendering templates.

mod capability;
mod helpers;
mod wire;

use bolero::check;

use super::*;
use crate::shards::context::TemplateVars;
use helpers::shard_facts::ShardFacts;

#[test]
fn a_template_written_or_serialized_loads_back_to_one_that_renders_alike() {
    check!()
        .with_type::<(ShardTemplate, ShardFacts)>()
        .for_each(|(template, shard)| {
            let again = template.to_string().parse::<ShardTemplate>();
            let ctx = TemplateContext::from(shard);
            assert_eq!(
                again.map(|t| t.render_shard(&ctx)),
                Ok(template.render_shard(&ctx))
            );
            let json = serde_json::to_value(template).unwrap_or_default();
            assert_eq!(json.as_str(), Some(template.to_string().as_str()));
            let back = serde_json::from_value::<ShardTemplate>(json).ok();
            assert_eq!(
                back.map(|t| t.render_shard(&ctx)),
                Some(template.render_shard(&ctx))
            );
        });
}

#[test]
fn any_text_that_parses_writes_out_and_parses_to_the_same_template() {
    check!().with_type::<String>().for_each(|raw| {
        let Ok(template) = raw.parse::<ShardTemplate>() else {
            return;
        };
        assert_eq!(template.to_string().parse::<ShardTemplate>(), Ok(template));
    });
}

#[test]
fn doubled_braces_render_as_single_ones_and_nothing_else_changes() {
    check!().with_type::<(Vec<bool>, ShardFacts)>().for_each(
        |(braces, shard)| {
            let raw: String = braces
                .iter()
                .map(|open| if *open { "{{" } else { "}}" })
                .collect();
            let want: String = braces
                .iter()
                .map(|open| if *open { '{' } else { '}' })
                .collect();
            let rendered = raw
                .parse::<ShardTemplate>()
                .map(|t| t.render_shard(&TemplateContext::from(shard)));
            assert_eq!(rendered, Ok(Ok(Rendered(want))));
        },
    );
}

#[test]
fn a_variable_missing_from_the_vars_input_fails_to_render() {
    check!()
        .with_type::<(TemplateVariable, ShardFacts)>()
        .for_each(|(name, shard)| {
            let vars = TemplateVars::new();
            let ctx = TemplateContext {
                vars: &vars,
                ..TemplateContext::from(shard)
            };
            let raw = format!("x{{{name}}}");
            let rendered =
                raw.parse::<ShardTemplate>().map(|t| t.render_shard(&ctx));
            let unknown = PlanError::UnknownVariable {
                template: InputText(raw),
                name: name.clone(),
            };
            assert_eq!(rendered, Ok(Err(unknown)));
        });
}

#[test]
fn the_built_in_variables_render_the_shards_own_values() {
    check!().with_type::<ShardFacts>().for_each(|shard| {
        let raw = "{run_id}.{run_attempt}.{sha}.{event}.{group}.{pool}.\
{index}.{cpus}.{ram}.{concurrency}.{workers}";
        let ShardFacts {
            run,
            group,
            pool,
            index,
            profile,
            ..
        } = shard;
        let want = format!(
            "{}.{}.{}.{}.{}.{}.{}.{}.{}.{}.{}",
            run.run_id.0,
            run.run_attempt.0,
            run.sha,
            run.event,
            group,
            pool,
            index.0,
            u16::from(profile.cpus),
            profile.runner_ram().0,
            u8::from(profile.concurrency),
            profile.task_workers().0,
        );
        let ctx = TemplateContext::from(shard);
        let rendered =
            raw.parse::<ShardTemplate>().map(|t| t.render_shard(&ctx));
        assert_eq!(rendered, Ok(Ok(Rendered(want))));
    });
}

#[test]
fn two_templates_are_equal_exactly_when_they_write_the_same_text() {
    check!()
        .with_type::<(ShardTemplate, ShardTemplate)>()
        .for_each(|(a, b)| {
            assert_eq!(a == b, a.to_string() == b.to_string());
            assert_eq!(a, a);
        });
}
