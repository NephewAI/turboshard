//! The step summary and the explanations.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write;

use actions_rs::log::stop_commands_to;
use turboshard_plan::{JobGroup, PoolName};

use super::Report;
use crate::actions::protocol::Markdown;

impl Report<'_> {
    /// The pools each group's shards went to, with how many each.
    fn pools(&self, group: &JobGroup) -> String {
        let mut used: BTreeMap<&PoolName, u32> = BTreeMap::new();
        let shards = self.plan.shards.iter();
        for shard in shards.filter(|shard| shard.entry.group == *group) {
            let count = used.entry(&shard.entry.pool).or_default();
            *count = count.saturating_add(1);
        }
        let each = used.iter().map(|(pool, count)| format!("{pool} ×{count}"));
        each.collect::<Vec<_>>().join(", ")
    }

    /// The step summary: a table of groups, then the counts and the notes.
    pub(super) fn summary(&self) -> Markdown {
        let plan = self.plan;
        let mut text = String::from(
            "## turboshard plan\n\n\
             | group | shards | pools | planned seconds |\n\
             | --- | ---: | --- | ---: |\n",
        );
        for (group, sum) in &plan.groups {
            let pools = self.pools(group).replace('|', "\\|");
            let group = group.to_string().replace('|', "\\|");
            let (shards, seconds) = (sum.shards.0, sum.planned_seconds.0);
            writeln!(text, "| {group} | {shards} | {pools} | {seconds} |").ok();
        }
        let skipped = &plan.skipped;
        let (tasks, hits) = (plan.tasks.len(), skipped.cache_hits.0);
        writeln!(
            text,
            "\n{tasks} tasks planned · {hits} cache hits skipped · \
             {} deferred",
            skipped.deferred.0
        )
        .ok();
        for note in &plan.notes {
            writeln!(text, "\n> {note}").ok();
        }
        Markdown::from(text)
    }

    /// The reasons for each task the `explain` input named, as log lines.
    pub(in crate::commands::plan) fn explain(&self, log: &mut impl Write) {
        let mut lines = self.plan.explanations.iter().flat_map(|explanation| {
            let reasons = explanation.reasons.iter().map(|reason| {
                let step = format!("{:?}", reason.step).to_lowercase();
                format!("  {step:<9} {}", reason.text)
            });
            std::iter::once(format!("explain {}", explanation.task))
                .chain(reasons)
        });
        if !self.plan.explanations.is_empty() {
            stop_commands_to(log)
                .and_then(|mut stopped| {
                    lines.try_for_each(|line| writeln!(stopped, "{line}"))?;
                    stopped.finish().map(|_| ())
                })
                .ok();
        }
    }
}
