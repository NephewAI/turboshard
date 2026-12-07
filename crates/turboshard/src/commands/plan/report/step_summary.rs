//! The step summary table and the log lines that explain task placement.

use std::io::Write;

use actions_rs::log::stop_commands_to;
use askama::Template;
use itertools::Itertools as _;
use turboshard_plan::{JobGroup, PlanNote};

use super::PlanReport;

/// One job group's row in the step summary table.
struct GroupRow {
    /// The group name, escaped for a table cell.
    group: String,
    /// The pools its shards went to, escaped for a table cell.
    pools: String,
    /// The number of shards in the group.
    shards: u16,
    /// The planned run time of the group in seconds.
    seconds: u64,
}

/// The template of the step summary: a table of groups, then the counts and the
/// notes.
#[derive(Template)]
#[template(path = "plan_summary.md.askama", escape = "none")]
struct PlanSummary<'a> {
    /// One row per job group.
    rows: Vec<GroupRow>,
    /// The number of tasks the plan schedules.
    tasks: usize,
    /// The number of tasks left out because the remote cache hits.
    hits: u32,
    /// The number of tasks that `defer-to` left for the other run.
    later: u32,
    /// The warnings the plan raised.
    notes: &'a [PlanNote],
}

impl PlanReport<'_> {
    /// Lists the pools that the group's shards went to, with the shard count of
    /// each.
    fn render_group_pools(&self, group: &JobGroup) -> String {
        self.plan
            .shards
            .iter()
            .filter(|shard| shard.entry.group == *group)
            .map(|shard| &shard.entry.pool)
            .sorted()
            .dedup_with_count()
            .map(|(count, pool)| format!("{pool} ×{count}"))
            .join(", ")
    }

    /// Renders the step summary: a table of groups, then the counts and the
    /// notes.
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

    /// Writes the reasons for each task named by the `explain` input as log
    /// lines.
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
