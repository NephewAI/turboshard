//! The rendering of a shard draft into its matrix entry.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::draft::ShardDraft;
use super::renderer::ShardRenderer;
use crate::duration::{round_up_seconds, sum_saturating};
use crate::error::PlanError;
use crate::names::{CapName, JobGroup, ShardName};
use crate::shards::context::{ShardIndex, TemplateContext};
use crate::shards::matrix::{CapFlag, MatrixEntry, MatrixTask};
use crate::tasks::input::TaskKey;

/// A shard's tasks, highest rank first, with their total time in seconds.
type ListedTasks = (Vec<MatrixTask>, Duration);

impl ShardRenderer<'_, '_> {
    /// Renders the matrix entry of a draft.
    pub(super) fn render_entry(
        &self,
        group: &JobGroup,
        index: ShardIndex,
        total: usize,
        draft: &ShardDraft<'_>,
    ) -> Result<MatrixEntry, PlanError> {
        let request = self.prepared.request;
        let pool = draft.pool;
        let ctx = self.build_template_context(group, index, draft);
        let (tasks, seconds) = self.list_tasks(&draft.runs, &ctx)?;
        let place = format!("{group} {}/{total}", index.0);
        Ok(MatrixEntry {
            name: ShardName(format!("{place} · {}", pool.name)),
            group: group.clone(),
            index,
            pool: pool.name.clone(),
            runs_on: pool.runs_on.render_shard(&ctx)?,
            cpus: pool.shard.cpus,
            ram: pool.shard.shared_ram(),
            concurrency: pool.shard.concurrency,
            workers: pool.shard.task_workers(),
            seconds,
            needs: self.flag_setups(&draft.setup),
            has: pool.has.iter().map(|c| (c.clone(), CapFlag::On)).collect(),
            env: Self::render_templates(request.env.iter(), &ctx)?,
            sparse: self.render_sparse(&draft.runs, pool),
            holds: self.list_setup_holds(draft),
            tasks,
            dependencies: self.list_outside_dependencies(&draft.runs),
        })
    }

    /// Builds what a template can name for this shard.
    fn build_template_context<'c>(
        &'c self,
        group: &'c JobGroup,
        index: ShardIndex,
        draft: &'c ShardDraft<'_>,
    ) -> TemplateContext<'c> {
        let request = self.prepared.request;
        TemplateContext {
            run: &request.run,
            vars: &request.vars,
            group,
            pool: &draft.pool.name,
            index,
            profile: &draft.pool.shard,
            needs: &draft.needs,
            has: &draft.pool.has,
        }
    }

    /// Builds a flag for every setup capability that says whether the shard
    /// needs it.
    fn flag_setups(
        &self,
        setup: &BTreeSet<CapName>,
    ) -> BTreeMap<CapName, CapFlag> {
        let setups = self.prepared.request.capabilities.setup_capabilities();
        setups
            .map(|(name, _)| {
                (name.clone(), CapFlag::from(setup.contains(name)))
            })
            .collect()
    }

    /// Lists, for each setup that the shard runs, the shard's tasks tagged
    /// `before:` that setup.
    fn list_setup_holds(
        &self,
        draft: &ShardDraft<'_>,
    ) -> BTreeMap<CapName, BTreeSet<TaskKey>> {
        let tagged = self.prepared.group_before_tags(&draft.runs);
        tagged
            .into_iter()
            .filter(|(name, _)| draft.setup.contains(name))
            .collect()
    }

    /// Lists the shard's tasks in start order, with their total time.
    fn list_tasks(
        &self,
        runs: &BTreeSet<usize>,
        ctx: &TemplateContext<'_>,
    ) -> Result<ListedTasks, PlanError> {
        let ranks = self.rank_runs(runs);
        let nodes = runs.iter().filter_map(|at| {
            Some((
                self.prepared.find_task_at(*at)?,
                self.prepared.weights.get(*at)?,
                ranks.get(at).copied().unwrap_or_default(),
            ))
        });
        let mut nodes: Vec<_> = nodes.collect();
        nodes.sort_by(|((a, _), _, x), ((b, _), _, y)| {
            y.cmp(x).then_with(|| a.cmp(b))
        });
        let total =
            sum_saturating(nodes.iter().map(|(_, weight, _)| weight.duration));
        let total = ctx.profile.time_factor.scale_duration(total);
        let tasks = nodes.into_iter().map(|((id, task), _, start)| {
            Ok(MatrixTask {
                id: id.clone(),
                rank: round_up_seconds(start.rank),
                promotion: start.promotion,
                hash: task.hash.clone(),
                parts: task.parts.clone(),
                env: self.render_overlaid(id, task, ctx)?,
            })
        });
        Ok((
            tasks.collect::<Result<_, PlanError>>()?,
            round_up_seconds(total),
        ))
    }
}
