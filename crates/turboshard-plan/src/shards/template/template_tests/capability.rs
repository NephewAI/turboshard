//! Property tests for the `needs.` and `has.` variables.

use bolero::check;

use super::helpers::shard_facts::ShardFacts;
use super::*;
use crate::names::CapName;

#[test]
fn a_capability_variable_renders_whether_the_shard_needs_or_has_it() {
    check!()
        .with_type::<(CapName, ShardFacts)>()
        .for_each(|(cap, shard)| {
            let raw = format!("{{needs.{cap}}}|{{has.{cap}}}");
            let want = format!(
                "{}|{}",
                shard.needs.contains(cap),
                shard.has.contains(cap)
            );
            let rendered = raw
                .parse::<ShardTemplate>()
                .map(|t| t.render_shard(&TemplateContext::from(shard)));
            assert_eq!(rendered, Ok(Ok(Rendered(want))));
        });
}
