//! Properties of rendering templates.

mod support;
mod wire;

use bolero::check;

use super::*;
use crate::context::Vars;
use support::Shard;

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
        let raw = "{run_id}.{run_attempt}.{sha}.{event}.{group}.{pool}.\
{index}.{cpus}.{ram}.{concurrency}.{workers}";
        let Shard {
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
            profile.cpus.get(),
            profile.ram().0,
            profile.concurrency.get(),
            profile.workers().0,
        );
        let ctx = shard.context();
        let rendered = raw.parse::<Template>().map(|t| t.render(&ctx));
        assert_eq!(rendered, Ok(Ok(Rendered(want))));
    });
}

#[test]
fn two_templates_are_equal_exactly_when_they_write_the_same_text() {
    check!()
        .with_type::<(Template, Template)>()
        .for_each(|(a, b)| {
            assert_eq!(a == b, a.to_string() == b.to_string());
            assert_eq!(a, a);
        });
}
