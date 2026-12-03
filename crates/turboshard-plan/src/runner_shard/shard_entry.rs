//! The matrix entry of a draft.

use std::collections::{BTreeMap, BTreeSet};

use super::env_renderer::EnvRenderer;
use super::shard_draft::ShardDraft;
use super::shard_renderer::ShardRenderer;
use crate::duration::{DurationMillis, DurationSeconds};
use crate::matrix_entry::{CapFlag, MatrixEntry, MatrixTask};
use crate::names::{CapName, JobGroup, ShardName};
use crate::plan_error::PlanError;
use crate::runner_pool::{RenderedRunsOn, RunnerPool, RunsOn};
use crate::template_context::{ShardIndex, TemplateContext};

/// A shard's tasks, shortest first, and their total seconds.
type ListedTasks = (Vec<MatrixTask>, DurationSeconds);

impl ShardRenderer<'_, '_> {
    /// The matrix entry of a draft.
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
        let env = EnvRenderer {
            overlays: &request.overlays,
            ctx: &ctx,
        };
        let (tasks, seconds) = self.list_tasks(&draft.runs, &env)?;
        let place = format!("{group} {}/{total}", index.0);
        Ok(MatrixEntry {
            name: ShardName(format!("{place} · {}", pool.name)),
            group: group.clone(),
            index,
            pool: pool.name.clone(),
            runs_on: Self::render_runs_on(pool, &ctx)?,
            cpus: pool.shard.cpus,
            ram: pool.shard.runner_ram(),
            concurrency: pool.shard.concurrency,
            workers: pool.shard.task_workers(),
            seconds,
            needs: self.flag_setups(&draft.setup),
            has: pool.has.iter().map(|c| (c.clone(), CapFlag::On)).collect(),
            env: env.render_all(request.env.iter())?,
            tasks,
        })
    }

    /// What a template can name for this shard.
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

    /// A flag for every setup capability: whether the shard needs it.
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

    /// The pool's `runs-on`, with a label template filled in.
    fn render_runs_on(
        pool: &RunnerPool,
        ctx: &TemplateContext<'_>,
    ) -> Result<RenderedRunsOn, PlanError> {
        Ok(match &pool.runs_on {
            RunsOn::Label(template) => {
                RenderedRunsOn::Label(template.render_shard(ctx)?)
            }
            RunsOn::Labels(labels) => RenderedRunsOn::Labels(labels.clone()),
            RunsOn::Group(own) => RenderedRunsOn::Group {
                group: own.group.clone(),
                labels: own.labels.clone(),
            },
        })
    }

    /// The shard's tasks, shortest first, and their total seconds.
    fn list_tasks(
        &self,
        runs: &BTreeSet<usize>,
        env: &EnvRenderer<'_, '_>,
    ) -> Result<ListedTasks, PlanError> {
        let nodes = runs.iter().filter_map(|at| {
            Some((self.prepared.find_task_at(*at)?, self.weights.get(*at)?))
        });
        let mut nodes: Vec<_> = nodes.collect();
        nodes.sort_by(|((a, _), x), ((b, _), y)| {
            x.duration.cmp(&y.duration).then_with(|| a.cmp(b))
        });
        let total: DurationMillis =
            nodes.iter().map(|(_, weight)| weight.duration).sum();
        let tasks = nodes.into_iter().map(|((id, task), weight)| {
            Ok(MatrixTask {
                id: id.clone(),
                seconds: DurationSeconds::from(weight.duration),
                hash: task.hash.clone(),
                env: env.render_overlaid(id, task)?,
            })
        });
        Ok((
            tasks.collect::<Result<_, PlanError>>()?,
            DurationSeconds::from(total),
        ))
    }
}
