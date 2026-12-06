//! The step summary and the explanations.

use std::collections::BTreeMap;
use std::io::Write;

use actions_rs::log::stop_commands_to;
use askama::Template;
use turboshard_plan::{JobGroup, PlanNote, PoolName};

use super::PlanReport;

/// One group's row in the step summary.
struct GroupRow {
    /// The group's name, safe in a table cell.
    group: String,
    /// The pools its shards went to, safe in a table cell.
    pools: String,
    /// Its shards.
    shards: u16,
    /// Its planned seconds.
    seconds: u64,
}

/// The step summary: a table of groups, then the counts and the notes.
#[derive(Template)]
#[template(path = "plan_summary.md.askama", escape = "none")]
struct PlanSummary<'a> {
    /// A row per group.
    rows: Vec<GroupRow>,
    /// The tasks planned.
    tasks: usize,
    /// The planned tasks that hit the remote cache.
    hits: u32,
    /// The tasks `defer-to` left for a later run.
    later: u32,
    /// The warnings.
    notes: &'a [PlanNote],
}

impl PlanReport<'_> {
    /// The pools each group's shards went to, with how many each.
    fn render_group_pools(&self, group: &JobGroup) -> String {
        let used = self
            .plan
            .shards
            .iter()
            .filter(|shard| shard.entry.group == *group)
            .fold(BTreeMap::<&PoolName, u32>::new(), |mut used, shard| {
                let count = used.entry(&shard.entry.pool).or_default();
                *count = count.saturating_add(1);
                used
            });
        let each = used.iter().map(|(pool, count)| format!("{pool} ×{count}"));
        each.collect::<Vec<_>>().join(", ")
    }

    /// The step summary: a table of groups, then the counts and the notes.
    pub(super) fn render_step_summary(&self) -> String {
        let plan = self.plan;
        let rows = plan.groups.iter().map(|(group, sum)| GroupRow {
            group: group.to_string().replace('|', "\\|"),
            pools: self.render_group_pools(group).replace('|', "\\|"),
            shards: sum.shards.0,
            seconds: sum.planned_seconds.as_secs(),
        });
        PlanSummary {
            rows: rows.collect(),
            tasks: plan.tasks.len(),
            hits: plan.skipped.cache_hits.0,
            later: plan.skipped.deferred.0,
            notes: &plan.notes,
        }
        .to_string()
    }

    /// The reasons for each task the `explain` input named, as log lines.
    pub(in crate::commands::plan) fn log_explanations(
        &self,
        log: &mut impl Write,
    ) {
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
